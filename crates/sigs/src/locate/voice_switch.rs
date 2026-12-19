//! Discord's "switch voice channel?" check for `ui.skip-voice-switch-confirmation`.
//!
//! From 2.0, `(client, channel) -> bool` in `ops/voice_options.rs`, asked
//! before a join: `true` opens the confirmation, `false` joins at once.

use crate::{
   Found,
   index::Index,
   locate::{
      stack_arity,
      voice_join::JOIN_VOICE_RUN_OP,
   },
};

const CHANNEL_CHANGE_ALERT: &[u8] = b"libdiscord.voice.channel_change_alert";
/// Leaves out the pref's getter, which loads the same key elsewhere.
const VOICE_OPTIONS: &str = "ops/voice_options.rs";
/// Loaded by the settings sync codec in the same file, never by the check.
const SYNC_NAME: &[u8] = b"switch_channel_warning_enabled";
/// Words `runtime-desktop`'s detour forwards, all in registers on every
/// target.
const ARGS: usize = 4;
/// Callers a check may have before it looks like a shared helper (2 on
/// 2.0.101652, the join's confirm wrapper and one other join path).
const MAX_CALLERS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SwitchConfirm {
   /// The check's entry.
   Check(usize),
   /// A build from before 2.0, whose joins never run the check.
   BeforeJoinOps,
}

/// Locates the function deciding whether a voice switch asks first.
pub fn switch_confirm(ix: &Index<'_>) -> Found<SwitchConfirm> {
   if ix.literal(JOIN_VOICE_RUN_OP).is_empty() {
      return Ok(SwitchConfirm::BeforeJoinOps);
   }
   let codecs = ix.literal(SYNC_NAME);
   let check = ix
      .literal(CHANNEL_CHANGE_ALERT)
      .and(&ix.source(VOICE_OPTIONS))
      .filter(|func| codecs.iter().all(|codec| codec.start != func.start))
      .one("voice switch confirmation check")?;
   let callers = check.callers().len();
   if !(1..=MAX_CALLERS).contains(&callers) {
      return Err(format!(
         "voice switch check at {:#x} has {callers} callers, expected 1 to {MAX_CALLERS}",
         check.start
      ));
   }
   match stack_arity(ix, &check) {
      Some(arity) if arity > ARGS => {
         Err(format!(
            "voice switch check at {:#x} takes {arity} arguments, expected at most {ARGS}",
            check.start
         ))
      },
      _ => Ok(SwitchConfirm::Check(check.start)),
   }
}
