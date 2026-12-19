use std::time::Duration;

use plugin_harness::scenario;

scenario!(joins_on_the_second_click_only, |app| {
   let voice = app.server().channel();

   assert!(!app.joins_voice(voice));
   assert!(app.joins_voice(voice));
   assert!(!app.joins_voice(voice));
});

scenario!(starts_over_on_another_channel, |app| {
   let server = app.server();
   let (first, second) = (server.channel(), server.channel());

   assert!(!app.joins_voice(first));
   assert!(!app.joins_voice(second));
   assert!(app.joins_voice(second));
});

scenario!(takes_a_slow_second_click_as_a_first, |app| {
   let voice = app.server().channel();
   app.setting("windowMs").number(1.0);

   assert!(!app.joins_voice(voice));
   app.elapse(Duration::from_millis(20));
   assert!(!app.joins_voice(voice));
});

scenario!(joins_from_a_button_on_one_press, |app| {
   let voice = app.server().channel();

   assert!(app.joins_voice_by_button(voice));
   assert!(!app.joins_voice(voice));
});

scenario!(skips_the_switch_confirmation, |app| {
   assert!(app.skips_voice_switch_confirmation());
});
