//! A stand-in for the game, to try a deck without it: synthetic telemetry on the game's port.
//!
//! `cargo run -p sc-streamdeck --example fake_game [seconds per scene]`. The scenes go round: pilot
//! seat, mining, salvage, scanning, on foot. Actions the deck triggers are printed. Not for use
//! while the game runs, which owns the port.

use std::time::Duration;

use sc_streamdeck::demo::frame_at;
use sc_telemetry_mock::{AfterFrames, MockServer};
use sc_telemetry_proto::v1::{ActorCrewRole, ActorLocomotionState, ActorOperatorMode};
use tokio::net::{TcpListener, TcpStream};

const GAME: &str = "127.0.0.1:2942";
const FRAMES_PER_SECOND: u16 = 20;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let seconds: u16 = std::env::args()
        .nth(1)
        .and_then(|seconds| seconds.parse().ok())
        .unwrap_or(12);
    let scenes = [
        Some(ActorOperatorMode::Flight),
        Some(ActorOperatorMode::Mining),
        Some(ActorOperatorMode::Salvage),
        Some(ActorOperatorMode::Scanning),
        None,
    ];
    let per_scene = seconds * FRAMES_PER_SECOND;
    let frames = (0u16..).zip(scenes).flat_map(|(index, operator)| {
        (0..per_scene).map(move |step| {
            let at = f32::from(index * per_scene + step) / f32::from(FRAMES_PER_SECOND);
            let mut frame = frame_at(at);
            if let Some(state) = frame.actor.as_mut().and_then(|actor| actor.state.as_mut()) {
                match operator {
                    Some(mode) => {
                        state.locomotion = ActorLocomotionState::Seated as i32;
                        state.crew_role = ActorCrewRole::Pilot as i32;
                        state.operator_mode = Some(mode as i32);
                    }
                    None => {
                        state.locomotion = ActorLocomotionState::OnFoot as i32;
                        state.crew_role = ActorCrewRole::Unspecified as i32;
                        state.operator_mode = None;
                        frame.vehicle = None;
                        frame.weapons = None;
                    }
                }
            }
            frame
        })
    });

    let mock = MockServer::builder()
        .frames(frames)
        .interval(Duration::from_secs(1) / u32::from(FRAMES_PER_SECOND))
        .after_frames(AfterFrames::EndStream)
        .start()
        .await;
    let listener = TcpListener::bind(GAME).await?;
    println!("fake game on {GAME}");

    let target = mock.addr();
    tokio::spawn(async move {
        while let Ok((mut deck, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut game = TcpStream::connect(target).await?;
                tokio::io::copy_bidirectional(&mut deck, &mut game).await
            });
        }
    });

    let mut seen = 0;
    loop {
        tokio::time::sleep(Duration::from_millis(200)).await;
        let calls = mock.counters().trigger_calls;
        for action in &calls[seen..] {
            println!("triggered {action}");
        }
        seen = calls.len();
    }
}
