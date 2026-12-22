//! Keeps one failure from ending the game for everyone who's connected.

use bevy::ecs::error::{
    BevyError, ErrorContext, FallbackErrorHandler, Severity, error, match_severity,
};
use bevy::prelude::*;
use lightyear::prelude::Linked;
use lightyear::prelude::server::Server;
use std::panic::resume_unwind;

/// Logs failed systems and commands once the server is running, where Bevy would stop it.
/// Until then they still stop it, so a server that can't open its port doesn't linger.
///
/// Only the real server adds this. Tests leave it out, so that a failure fails them.
pub struct KeepRunningPlugin;

impl Plugin for KeepRunningPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(keep_running);
    }
}

/// `Linked` means the port is open. `Started` comes too early, because lightyear adds it even if
/// opening the port fails.
fn keep_running(linked: On<Add<Linked>>, servers: Query<(), With<Server>>, mut commands: Commands) {
    if !servers.contains(linked.entity) {
        return;
    }
    commands.insert_resource(FallbackErrorHandler(log_failure));
}

/// A panic still stops the server, because whatever it interrupted may be half finished.
fn log_failure(mut failure: BevyError, context: ErrorContext) {
    if let Some(panic) = failure.take_payload() {
        resume_unwind(panic);
    }
    match failure.severity() {
        Severity::Panic => error(failure, context),
        _ => match_severity(failure, context),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn app_running<M>(
        system: impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, M>,
    ) -> App {
        let mut app = App::new();
        app.add_plugins(KeepRunningPlugin);
        app.add_systems(Update, system);
        app
    }

    fn fail() -> Result {
        Err("something went wrong".into())
    }

    fn fail_mildly() -> Result {
        Err(BevyError::new(Severity::Warning, "something looks off"))
    }

    fn panic_outright() {
        panic!("something broke");
    }

    fn survives_an_update(app: &mut App) -> bool {
        catch_unwind(AssertUnwindSafe(|| app.update())).is_ok()
    }

    #[spec]
    fn failures() {
        given("a server with a system that fails", || {
            let mut app = app_running(fail);

            when("it hasn't started yet", || {
                let survived = survives_an_update(&mut app);

                test("the failure stops it", || {
                    assert!(!survived);
                });
            });

            when("it has started", || {
                app.world_mut().spawn((Server, Linked));
                app.world_mut().flush();
                let survived = survives_an_update(&mut app);

                test("it keeps running", || {
                    assert!(survived);
                });
            });
        });

        given("a running server with a system that fails mildly", || {
            let mut app = app_running(fail_mildly);
            app.world_mut().spawn((Server, Linked));
            app.world_mut().flush();

            when("a frame runs", || {
                let survived = survives_an_update(&mut app);

                test("it keeps running", || {
                    assert!(survived);
                });
            });
        });

        given("a running server with a system that panics", || {
            let mut app = app_running(panic_outright);
            app.world_mut().spawn((Server, Linked));
            app.world_mut().flush();

            when("a frame runs", || {
                let survived = survives_an_update(&mut app);

                test("the panic stops it", || {
                    assert!(!survived);
                });
            });
        });
    }
}
