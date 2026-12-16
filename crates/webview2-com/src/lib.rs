extern crate webview2_com_sys;
pub use webview2_com_sys::Microsoft;

#[macro_use]
extern crate webview2_com_macros;

mod callback;
mod options;
mod pwstr;

use std::{fmt, sync::mpsc};

use windows::{
    core::HRESULT,
    Win32::UI::WindowsAndMessaging::{self, MSG},
};

pub use callback::*;
pub use options::*;
pub use pwstr::*;

#[derive(Debug)]
pub enum Error {
    WindowsError(windows::core::Error),
    CallbackError(String),
    TaskCanceled,
    SendError,
}

impl std::error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl From<windows::core::Error> for Error {
    fn from(err: windows::core::Error) -> Self {
        Self::WindowsError(err)
    }
}

impl From<HRESULT> for Error {
    fn from(err: HRESULT) -> Self {
        Self::WindowsError(windows::core::Error::from(err))
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// The WebView2 threading model runs everything on the UI thread, including callbacks which it triggers
/// with `PostMessage`, and we're using this here because it's waiting for some async operations in WebView2
/// to finish before starting the main message loop. As long as there are no pending results in `rx`, it
/// will pump Window messages and check for a result after each message is dispatched.
///
/// `GetMessage` is a blocking call, so if we want to send results from another thread, senders from other
/// threads should "kick" the message loop after sending the result by calling `PostThreadMessage` with an
/// ignorable/unhandled message such as `WM_APP`.
pub fn wait_with_pump<T>(rx: mpsc::Receiver<T>) -> Result<T> {
    let mut msg = MSG::default();

    loop {
        match rx.try_recv() {
            Ok(result) => return Ok(result),
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => return Err(Error::TaskCanceled),
        }

        unsafe {
            match WindowsAndMessaging::GetMessageA(&mut msg, None, 0, 0).0 {
                -1 => {
                    return Err(windows::core::Error::from_thread().into());
                }
                0 => return Err(Error::TaskCanceled),
                _ => {
                    let _ = WindowsAndMessaging::TranslateMessage(&msg);
                    WindowsAndMessaging::DispatchMessageA(&msg);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::{
        Foundation::{LPARAM, WPARAM},
        System::Threading::GetCurrentThreadId,
        UI::WindowsAndMessaging::{PostThreadMessageA, WM_APP},
    };

    #[test]
    fn wait_with_pump_returns_queued_value_even_if_sender_dropped() {
        let (tx, rx) = mpsc::channel();
        tx.send(42).unwrap();
        drop(tx);
        assert_eq!(wait_with_pump(rx).unwrap(), 42);
    }

    #[test]
    fn wait_with_pump_returns_task_canceled_when_disconnected() {
        let (tx, rx) = mpsc::channel::<()>();
        drop(tx);
        assert!(matches!(wait_with_pump(rx), Err(Error::TaskCanceled)));
    }

    #[test]
    fn wait_with_pump_exits_on_async_disconnect_after_kick() {
        let (tx, rx) = mpsc::channel::<()>();
        let tid = unsafe { GetCurrentThreadId() };
        let handle = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(20));
            drop(tx);
            unsafe {
                let _ = PostThreadMessageA(tid, WM_APP, WPARAM(0), LPARAM(0));
            }
        });
        assert!(matches!(wait_with_pump(rx), Err(Error::TaskCanceled)));
        handle.join().unwrap();
    }

    #[test]
    fn wait_with_pump_returns_async_value_after_kick() {
        let (tx, rx) = mpsc::channel();
        let tid = unsafe { GetCurrentThreadId() };
        let handle = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(20));
            tx.send(99).unwrap();
            unsafe {
                let _ = PostThreadMessageA(tid, WM_APP, WPARAM(0), LPARAM(0));
            }
        });
        assert_eq!(wait_with_pump(rx).unwrap(), 99);
        handle.join().unwrap();
    }
}
