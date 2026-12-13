use avc_provider::{OpenAiCompatibleProvider, ProviderConfig};
use windows_sys::Win32::Security::Credentials::*;

fn target(url: &str) -> Vec<u16> {
    format!(
        "AdvancedVoiceControl/{}\0",
        url.trim().trim_end_matches('/')
    )
    .encode_utf16()
    .collect()
}
fn read(url: &str) -> Option<String> {
    let mut ptr = std::ptr::null_mut();
    // CredReadW owns the returned allocation until CredFree.
    unsafe {
        if CredReadW(target(url).as_ptr(), CRED_TYPE_GENERIC, 0, &mut ptr) == 0 {
            return None;
        }
        let result = if (*ptr).CredentialBlobSize > 0 {
            String::from_utf8(
                std::slice::from_raw_parts(
                    (*ptr).CredentialBlob,
                    (*ptr).CredentialBlobSize as usize,
                )
                .to_vec(),
            )
            .ok()
        } else {
            None
        };
        CredFree(ptr.cast());
        result
    }
}
pub fn update(url: &str, key: Option<&str>) -> Result<(), String> {
    if !avc_provider::valid_endpoint(url) {
        return Err("Endereço inválido.".into());
    }
    let mut name = target(url);
    let ok = if let Some(key) = key {
        let mut bytes = key.trim().as_bytes().to_vec();
        if bytes.is_empty() || bytes.len() > 2560 {
            return Err("Chave inválida.".into());
        }
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: name.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            CredentialBlob: bytes.as_mut_ptr(),
            CredentialBlobSize: bytes.len() as u32,
            ..Default::default()
        };
        unsafe { CredWriteW(&credential, 0) }
    } else {
        unsafe { CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) }
    };
    if ok == 0 {
        return Err("Não foi possível atualizar o Gestor de Credenciais.".into());
    }
    Ok(())
}
pub fn client(url: &str, model: &str, max_tokens: u32) -> Result<OpenAiCompatibleProvider, String> {
    let base_url = url.trim().trim_end_matches('/').to_owned();
    let api_key = read(&base_url).unwrap_or_default();
    OpenAiCompatibleProvider::new(ProviderConfig {
        api_key,
        base_url,
        model: model.trim().to_owned(),
        max_tokens,
    })
}
#[test]
fn windows_vault_round_trip() {
    let url = format!("https://test.invalid/{}", std::process::id());
    update(&url, Some("dummy")).unwrap();
    assert_eq!(read(&url).as_deref(), Some("dummy"));
    update(&url, None).unwrap();
    assert!(read(&url).is_none());
}
