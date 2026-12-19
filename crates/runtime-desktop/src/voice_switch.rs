//! Answers no to [`phoenix_sigs::locate::voice_switch`]'s check while a plugin
//! holds `ui.skip-voice-switch-confirmation`.

use std::sync::{
   OnceLock,
   atomic::{
      AtomicBool,
      Ordering,
   },
};

use phoenix_hook::image::Image;
use phoenix_sigs::locate::voice_switch::{
   self,
   SwitchConfirm,
};

/// `(client, channel) -> bool`, forwarding four words since every target
/// passes them in registers and the check reads at most two.
type ConfirmFn = unsafe extern "C" fn(usize, usize, usize, usize) -> bool;

static SKIP: AtomicBool = AtomicBool::new(false);
static ORIG_CONFIRM: OnceLock<ConfirmFn> = OnceLock::new();

/// Hooks the check from [`crate::prepare`], before Discord's threads run.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   let found = match crate::located::get("voice_switch::switch_confirm", || {
      voice_switch::switch_confirm(ix)
   }) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("voice switch: {err}");
         return;
      },
   };
   let SwitchConfirm::Check(check) = found else {
      log::info!("voice switch: no confirmation check before 2.0");
      return;
   };
   // SAFETY: runs before Discord's threads, and the detour forwards four
   // register words, at least as many as the check reads, and its bool.
   let detour = confirm as *const () as usize;
   if let Some(orig) = unsafe { crate::hook::<ConfirmFn>(image, check, detour, "voice switch") } {
      let _ = ORIG_CONFIRM.set(orig);
      log::info!("voice switch: hooked the confirmation check");
   }
}

pub fn ready() -> bool {
   ORIG_CONFIRM.get().is_some()
}

pub fn set_skip(skip: bool) {
   SKIP.store(skip, Ordering::Release);
}

extern "C" fn confirm(a0: usize, a1: usize, a2: usize, a3: usize) -> bool {
   let original = *ORIG_CONFIRM.wait();
   if SKIP.load(Ordering::Acquire) {
      return false;
   }
   // SAFETY: the trampoline runs the check with Discord's arguments.
   unsafe { original(a0, a1, a2, a3) }
}
