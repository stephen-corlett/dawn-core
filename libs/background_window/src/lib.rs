//! Keeps a program's windows out of the way when a coding agent starts it: they open
//! behind everything else, and leave the keyboard with whatever the person is using.
//!
//! Add [`BackgroundWindowPlugin`] after `DefaultPlugins`, which makes the window.

use bevy::prelude::*;
use bevy::window::WindowLevel;

/// `true` or `false` settles it. Anything else leaves it to [`AGENT_VAR`].
const SETTING_VAR: &str = "BACKGROUND_WINDOWS";
/// Coding agents set this to their own name in the programs they start.
const AGENT_VAR: &str = "AI_AGENT";

pub struct BackgroundWindowPlugin {
    pub background: bool,
}

impl BackgroundWindowPlugin {
    /// Decides from the process's environment variables.
    pub fn from_process() -> Self {
        let read = |name| std::env::var(name).unwrap_or_default();
        Self {
            background: opens_behind(&read(SETTING_VAR), &read(AGENT_VAR)),
        }
    }
}

fn opens_behind(setting: &str, agent: &str) -> bool {
    match setting {
        "true" => true,
        "false" => false,
        _ => !agent.is_empty(),
    }
}

impl Plugin for BackgroundWindowPlugin {
    fn build(&self, app: &mut App) {
        if !self.background {
            return;
        }
        let world = app.world_mut();
        for mut window in world.query::<&mut Window>().iter_mut(world) {
            window.focused = false;
            // An unfocused window still opens on top, where the person's next click would
            // land on it. It stays hidden through startup, so that's over in one frame.
            window.visible = false;
        }
        app.add_systems(Update, show_behind);
    }
}

#[derive(Default, Clone, Copy)]
enum Step {
    #[default]
    Show,
    SendBehind,
    Done,
}

/// Showing a window raises it, so sending it behind has to wait for the next frame.
fn show_behind(mut step: Local<Step>, mut windows: Query<&mut Window>) {
    *step = match *step {
        Step::Show => {
            windows
                .iter_mut()
                .for_each(|mut window| window.visible = true);
            Step::SendBehind
        }
        Step::SendBehind => {
            for mut window in &mut windows {
                window.window_level = WindowLevel::AlwaysOnBottom;
            }
            Step::Done
        }
        Step::Done => return,
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    fn app(background: bool) -> App {
        let mut app = App::new();
        app.world_mut().spawn(Window::default());
        app.add_plugins(BackgroundWindowPlugin { background });
        app
    }

    fn window(app: &mut App) -> Window {
        let world = app.world_mut();
        world.query::<&Window>().single(world).unwrap().clone()
    }

    #[spec]
    fn choosing_the_background() {
        given("a coding agent and no setting", || {
            when("the program starts", || {
                test("its windows open behind", || {
                    assert!(opens_behind("", "helper"));
                });
            });
        });

        given("a person and no setting", || {
            when("the program starts", || {
                test("its windows open in front", || {
                    assert!(!opens_behind("", ""));
                });
            });
        });

        given("a setting", || {
            when("the program starts", || {
                test("it wins over who started the program", || {
                    assert!(opens_behind("true", ""));
                    assert!(!opens_behind("false", "helper"));
                });
            });
        });
    }

    #[spec]
    fn opening_a_window() {
        given("a program in the background", || {
            let mut app = app(true);

            when("it's starting", || {
                let window = window(&mut app);

                test("its window is hidden and won't take focus", || {
                    assert!(!window.visible);
                    assert!(!window.focused);
                });
            });

            when("it has run for a few frames", || {
                (0..3).for_each(|_| app.update());
                let window = window(&mut app);

                test("its window shows behind the others, without focus", || {
                    assert!(window.visible);
                    assert!(!window.focused);
                    assert_eq!(window.window_level, WindowLevel::AlwaysOnBottom);
                });
            });
        });

        given("a program in the foreground", || {
            let mut app = app(false);

            when("it has run for a few frames", || {
                (0..3).for_each(|_| app.update());
                let window = window(&mut app);

                test("its window is left alone", || {
                    assert!(window.visible);
                    assert!(window.focused);
                    assert_eq!(window.window_level, WindowLevel::Normal);
                });
            });
        });
    }
}
