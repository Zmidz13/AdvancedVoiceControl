use avc_core::ActionOutcome;
use windows::Win32::{
    Media::Audio::{
        Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, eMultimedia,
        eRender,
    },
    System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    },
};
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
fn endpoint(level: Option<u8>) -> windows::core::Result<f32> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let _apartment = Apartment;
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let audio: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
        if let Some(percent) = level {
            audio.SetMasterVolumeLevelScalar(f32::from(percent) / 100., std::ptr::null())?;
        }
        audio.GetMasterVolumeLevelScalar()
    }
}
pub fn set(level: u8) -> Result<ActionOutcome, String> {
    if level > 100 {
        return Err("Usa um volume de 0 a 100.".into());
    }
    let actual = endpoint(Some(level)).map_err(|e| e.to_string())?;
    if (actual * 100. - f32::from(level)).abs() > 1. {
        return Err("Não foi possível verificar o volume.".into());
    }
    Ok(ActionOutcome {
        summary: format!("Volume a {level}%."),
        verified: true,
    })
}
#[test]
#[ignore = "Requires Windows playback endpoint. Read only."]
fn read_playback_level() {
    assert!((0.0..=1.0).contains(&endpoint(None).unwrap()));
}
