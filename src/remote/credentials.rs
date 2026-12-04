use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{net::Ipv4Addr, path::Path};

#[derive(Serialize, Deserialize)]
pub(super) struct Credentials {
    ip: Ipv4Addr,
    pub cert: Vec<u8>,
    pub key: Vec<u8>,
    pub token: String,
}

pub(super) fn load_or_create(folder: &Path, ip: Ipv4Addr, reset: bool) -> Result<Credentials> {
    let path = folder.join("remote-credentials.dpapi");
    if path.exists() && !reset {
        let sealed = std::fs::read(&path)?;
        ensure!(
            sealed.len() < 65536,
            "Configuration de télécommande invalide"
        );
        let plain = protect(&sealed, false)?;
        let value: Credentials = serde_json::from_slice(&plain)
            .context("Association illisible ; réinitialisez la télécommande")?;
        if value.ip == ip {
            return Ok(value);
        }
    }
    let rcgen::CertifiedKey { cert, key_pair } =
        rcgen::generate_simple_self_signed(vec![ip.to_string()])?;
    let credentials = Credentials {
        ip,
        cert: cert.der().to_vec(),
        key: key_pair.serialize_der(),
        token: format!(
            "{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        ),
    };
    let sealed = protect(&serde_json::to_vec(&credentials)?, true)?;
    std::fs::create_dir_all(folder)?;
    // Write then rename, so an interrupted write never leaves an unreadable association.
    let partial = path.with_extension("tmp");
    std::fs::write(&partial, sealed)
        .and_then(|()| std::fs::rename(&partial, &path))
        .context("Impossible de conserver l’association Android")?;
    Ok(credentials)
}

#[cfg(windows)]
fn protect(bytes: &[u8], encrypt: bool) -> Result<Vec<u8>> {
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
        },
    };
    ensure!(
        bytes.len() <= u32::MAX as usize,
        "Configuration trop volumineuse"
    );
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    // DPAPI reads the input for this call, allocates output with LocalAlloc and binds it to the current Windows user.
    let success = unsafe {
        if encrypt {
            CryptProtectData(
                &input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
    };
    ensure!(
        success != 0,
        "Windows n’a pas pu protéger ou ouvrir l’association"
    );
    // Successful DPAPI calls return a valid buffer of cbData bytes; copy before freeing with the matching allocator.
    let result =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe {
        LocalFree(output.pbData.cast());
    }
    Ok(result)
}

#[cfg(not(windows))]
fn protect(_: &[u8], _: bool) -> Result<Vec<u8>> {
    anyhow::bail!("La télécommande sécurisée est disponible dans la version Windows")
}
