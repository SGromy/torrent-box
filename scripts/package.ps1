$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    cargo build --locked --release
    if ($LASTEXITCODE -ne 0) { throw 'La compilation a échoué.' }
    New-Item -ItemType Directory -Force -Path 'dist' | Out-Null
    $executable = 'dist/TorrentBox.exe'
    try {
        Copy-Item -LiteralPath 'target/release/torrent-box.exe' -Destination $executable
    } catch [System.IO.IOException] {
        $executable = 'dist/TorrentBox-MiseAJour.exe'
        Copy-Item -LiteralPath 'target/release/torrent-box.exe' -Destination $executable
        Write-Warning 'Torrent Box est ouvert. La nouvelle version est disponible dans TorrentBox-MiseAJour.exe.'
    }
    Copy-Item -LiteralPath 'README.md' -Destination 'dist/README.md'
    Copy-Item -LiteralPath 'LICENSE' -Destination 'dist/LICENSE'
    Copy-Item -LiteralPath 'docs' -Destination 'dist' -Recurse -Force
    Compress-Archive -Path $executable,'dist/README.md','dist/LICENSE','dist/docs' -DestinationPath 'dist/TorrentBox-Windows.zip' -Force
    Get-FileHash -LiteralPath $executable -Algorithm SHA256
} finally {
    Pop-Location
}
