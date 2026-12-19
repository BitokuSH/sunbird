use std::cell::{
   Cell,
   RefCell,
};

use exports::sunbird::plugin::voice_join_handler::Verdict;
use sunbird::plugin::{
   host,
   ui::{
      Mounted,
      VoiceJoinOrigin,
      hook_voice_join_requests_from,
      skip_voice_switch_confirmation,
   },
};

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "windowMs",
      title = "Double-click window (ms)",
      description = "Maximum time between two clicks on the same voice channel to join it",
      default = 500.0
   )]
   window_ms: f64,
}

thread_local! {
   static HOOK: RefCell<Option<Mounted>> = const { RefCell::new(None) };
   /// Keeps the switch confirmation from taking the first click.
   static SKIP_CONFIRMATION: RefCell<Option<Mounted>> = const { RefCell::new(None) };
   /// The channel last clicked once, and when.
   static LAST_CLICK: Cell<Option<(u64, u64)>> = const { Cell::new(None) };
}

struct DoubleClickVoiceChannel;

#[sunbird_sdk::plugin(
   platform: "desktop",
   settings: Options,
   grants: [],
   description: "Requires double-clicking a voice channel to join it, with no switch confirmation",
   version: "0.2.0",
   author: "BitokuSH",
   // The first loader with the WIT functions this calls.
   min_sunbird: "2026.12.19.2211",
)]
impl Plugin for DoubleClickVoiceChannel {
   async fn init() -> Result<(), String> {
      // Buttons like an activity card's Join stay a single press on builds that
      // tell origins apart.
      let hook = hook_voice_join_requests_from(0, &[VoiceJoinOrigin::Channel]).map_err(|err| {
         format!(
            "voice channels still join on a single click here: {}",
            err.name()
         )
      })?;
      HOOK.set(Some(hook));
      // Builds before 2.0 never ask before a switch, so a refusal there leaves
      // nothing to skip.
      SKIP_CONFIRMATION.set(skip_voice_switch_confirmation().ok());
      Ok(())
   }

   fn voice_join_requested(_tag: u32, channel: u64) -> Verdict {
      let window = Options::load().window_ms.clamp(1.0, 5_000.0) as u64;
      let now = host::now();
      // `host::now` is wall-clock time, so a clock set back never counts as a double click.
      let double = LAST_CLICK.take().is_some_and(|(last, at)| {
         last == channel && now.checked_sub(at).is_some_and(|elapsed| elapsed <= window)
      });
      if double {
         return Verdict::Keep;
      }
      LAST_CLICK.set(Some((channel, now)));
      Verdict::Drop
   }
}
