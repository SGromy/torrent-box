$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$signingDirectory = Join-Path $env:LOCALAPPDATA 'TorrentBox/build-signing'
New-Item -ItemType Directory -Force -Path $signingDirectory | Out-Null
$keyFile = Join-Path $signingDirectory 'remote.p12'
$passwordFile = Join-Path $signingDirectory 'password.dpapi'
if (!$env:JAVA_HOME) { $env:JAVA_HOME = 'C:/Program Files/Java/jdk-22' }
try {
    if (!(Test-Path -LiteralPath $passwordFile)) {
        if (Test-Path -LiteralPath $keyFile) { throw 'Password file missing for existing signing key. Restore the signing backup.' }
        $randomBytes = [System.Security.Cryptography.RandomNumberGenerator]::GetBytes(32)
        $secret = ConvertTo-SecureString ([Convert]::ToBase64String($randomBytes)) -AsPlainText -Force
        $secret | ConvertFrom-SecureString | Set-Content -LiteralPath $passwordFile
    }
    $secret = (Get-Content -LiteralPath $passwordFile -Raw).Trim() | ConvertTo-SecureString
    $env:TORRENTBOX_SIGN_PASSWORD = [System.Net.NetworkCredential]::new('', $secret).Password
    $env:TORRENTBOX_KEYSTORE = $keyFile
    if (!(Test-Path -LiteralPath $keyFile)) {
        & "$env:JAVA_HOME/bin/keytool.exe" -genkeypair -keystore $keyFile -storetype PKCS12 -alias torrentbox-remote -keyalg RSA -keysize 3072 -validity 10000 -dname 'CN=Torrent Box Remote' -storepass:env TORRENTBOX_SIGN_PASSWORD -keypass:env TORRENTBOX_SIGN_PASSWORD
        if ($LASTEXITCODE -ne 0) { throw 'Signing key creation failed.' }
    }
    Push-Location (Join-Path $root 'android')
    try {
        ./gradlew.bat :app:assembleRelease :app:lintRelease --console=plain
        if ($LASTEXITCODE -ne 0) { throw 'Android build or lint failed.' }
    } finally { Pop-Location }
    New-Item -ItemType Directory -Force -Path (Join-Path $root 'dist') | Out-Null
    Copy-Item -LiteralPath (Join-Path $root 'android/app/build/outputs/apk/release/app-release.apk') -Destination (Join-Path $root 'dist/TorrentBox-Remote.apk')
    Get-FileHash -LiteralPath (Join-Path $root 'dist/TorrentBox-Remote.apk') -Algorithm SHA256
} finally {
    Remove-Item Env:TORRENTBOX_SIGN_PASSWORD -ErrorAction SilentlyContinue
    Remove-Item Env:TORRENTBOX_KEYSTORE -ErrorAction SilentlyContinue
}
