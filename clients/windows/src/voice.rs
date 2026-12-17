use windows::Win32::Media::Speech::{
    ISpRecoResult, ISpRecognizer, SPEI_RECOGNITION, SPEI_RESERVED1, SPEI_RESERVED2, SPEVENT, SPLO_STATIC, SPRS_ACTIVE,
    SpSharedRecognizer,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::core::{Interface, PCWSTR, PWSTR};

pub fn dictate() -> Result<String, String> {
    // The launcher thread owns this apartment. Drop the speech objects before closing it.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok() }.map_err(|e| e.to_string())?;
    let result = listen();
    unsafe { CoUninitialize() };
    result
}

fn listen() -> Result<String, String> {
    fn recognize() -> windows::core::Result<String> {
        unsafe {
            let recognizer: ISpRecognizer = CoCreateInstance(&SpSharedRecognizer, None, CLSCTX_ALL)?;
            let context = recognizer.CreateRecoContext()?;
            // SAPI's SPFEI macro includes both flag-check bits for every event mask.
            let interest = (1u64 << SPEI_RECOGNITION.0) | (1u64 << SPEI_RESERVED1.0) | (1u64 << SPEI_RESERVED2.0);
            context.SetNotifyWin32Event()?;
            context.SetInterest(interest, interest)?;
            let grammar = context.CreateGrammar(1)?;
            grammar.LoadDictation(PCWSTR::null(), SPLO_STATIC)?;
            grammar.SetDictationState(SPRS_ACTIVE)?;
            println!("Listening for one task with Windows speech recognition (up to 20 seconds)...");
            context.WaitForNotifyEvent(20_000)?;
            let mut event = SPEVENT::default();
            let mut fetched = 0;
            context.GetEvents(1, &mut event, &mut fetched)?;
            if fetched == 0 || event.lParam.0 == 0 {
                return Ok(String::new());
            }
            // Only SPEI_RECOGNITION is queued. SAPI transfers its result reference to the caller.
            let result = ISpRecoResult::from_raw(event.lParam.0 as *mut _);
            let mut words = PWSTR::null();
            result.GetText(0, u32::MAX, true, &mut words, None)?;
            let text = words.to_string();
            CoTaskMemFree(Some(words.as_ptr().cast()));
            Ok(text?)
        }
    }
    recognize().map_err(|e| e.to_string())
}
