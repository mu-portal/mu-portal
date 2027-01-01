//! The marks on the screens of a person, and what the server has as seen.

use std::sync::Arc;

use futures::StreamExt as _;
use mu_client::{PortalClient, PresenceState, ReadPositions, SurfaceAnswer, SurfaceId, WorldId};
use mu_proto::Device;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use super::SendText as _;
use super::process::{BOUND, PtyClient, Session, named, wait_until};

/// Waits until the top row of `client` is `tabs`.
pub async fn wait_tabs(client: &PtyClient, tabs: &str) {
    let what = format!("top row {tabs}");
    client.wait_top(&what, |top| top.trim_end() == tabs).await;
}

/// Waits until a row of `client` holds `text`.
pub async fn wait_text(client: &PtyClient, text: &str) {
    client
        .wait_rows(text, |rows| rows.iter().any(|row| row.contains(text)))
        .await;
}

/// The number of the line `text` that the game of `world` gives now.
pub async fn game_says(session: &mut Session, world: &str, text: &str) -> u64 {
    let client = session.server.client();
    client.send_text(world, text).await.unwrap();
    let line = format!("You say, \"{text}\"");
    session.line(world, &line).await.seq
}

/// The read position of the person in `stream` of `world`, or 0 with none.
pub async fn position(client: &PortalClient, world: &str, stream: &str) -> u64 {
    let mut answers = Box::pin(client.presence());
    let answer = wait_until(BOUND, "the presence", answers.next()).await;
    let positions = answer.expect("a first answer").positions;
    positions
        .iter()
        .find(|position| position.world == world && position.stream == stream)
        .map_or(0, |position| position.seq)
}

/// Waits until the person saw the event `seq` of `stream` of `world`.
pub async fn wait_position(client: &PortalClient, world: &str, stream: &str, seq: u64) {
    wait_until(BOUND, format_args!("position {seq} of {world}"), async {
        while position(client, world, stream).await < seq {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

impl Attached {
    /// Reports that the person saw the event `seq` of the stream `main` of `alpha/aria`, and waits
    /// until the server has it.
    pub async fn sees(&self, list: &PortalClient, seq: u64) {
        self.sees_in(list, "main", seq).await;
    }

    /// Reports that the person saw the event `seq` of `stream` of `alpha/aria`, and waits until the
    /// server has it.
    pub async fn sees_in(&self, list: &PortalClient, stream: &str, seq: u64) {
        let mut answers = Box::pin(list.presence());
        let answer = wait_until(BOUND, "the presence", answers.next()).await;
        let journal = answer.expect("a first answer").journal_id;
        let key = (named(list, "alpha/aria").await.id(), stream.to_owned());
        self.states.send_modify(|state| {
            state.journal_id = journal.into();
            state.positions = Arc::new(ReadPositions::from([(key, seq)]));
        });
        wait_position(list, "alpha/aria", stream, seq).await;
    }
}

/// A client that reports its presence until its drop.
pub struct Attached {
    task: JoinHandle<()>,
    /// The surface that the client runs.
    pub surface: SurfaceId,
    /// What the client reports.
    pub states: watch::Sender<PresenceState>,
}

impl Drop for Attached {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// `client` as an attached client of the device with the name `device`, which a person uses now. It
/// runs the surface `default`. Its current world is `alpha/aria` if the server lists that world,
/// and none if not. `list` is a client on the host of the server.
pub async fn attach(client: PortalClient, list: &PortalClient, device: &str) -> Attached {
    attach_as(client, list, "default", |record| record.name == device).await
}

/// `client` as an attached client of the host, as [`attach`] says.
pub async fn attach_host(client: &PortalClient) -> Attached {
    attach_surface(client, "default").await
}

/// `client` as an attached client of the host that runs the surface `surface`.
pub async fn attach_surface(client: &PortalClient, surface: &str) -> Attached {
    attach_as(client.clone(), client, surface, |record| record.on_host).await
}

/// Attaches a client of the host, which then leaves.
pub async fn left(client: &PortalClient) {
    drop(attach_host(client).await);
    wait_attached(client, |record| record.on_host, false).await;
}

async fn attach_as(
    client: PortalClient,
    list: &PortalClient,
    surface: &str,
    is_device: impl Fn(&Device) -> bool,
) -> Attached {
    let current = list.world_named("alpha/aria").await.unwrap();
    let current = current.map(|world| world.id());
    let (states, watched) = watch::channel(PresenceState {
        current_world: current,
        ..Default::default()
    });
    let answer = client.open_surface(surface).await.unwrap();
    let SurfaceAnswer::Opened(open) = answer else {
        panic!("the surface {surface} is in use");
    };
    let surface = open.opened().surface.id;
    let task = tokio::spawn(async move { client.keep_surface(open, || 0, watched, drop).await });
    wait_attached(list, is_device, true).await;
    // Another client of the device attaches it too, so only the world of the surface shows that
    // the server took a report of this client.
    if let Some(world) = current {
        wait_world(list, surface, world).await;
    }
    Attached {
        task,
        surface,
        states,
    }
}

/// Waits until no client runs a surface with the name `name`.
pub async fn wait_free(list: &PortalClient, name: &str) {
    wait_until(BOUND, format_args!("the surface {name} is free"), async {
        loop {
            let surfaces = list.list_surfaces().await.unwrap().surfaces;
            let mut runs = surfaces.iter().filter(|surface| surface.attached);
            if runs.all(|surface| surface.name != name) {
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
}

/// Waits until the surface with the id `surface` has the current world `world`.
pub async fn wait_world(list: &PortalClient, surface: SurfaceId, world: WorldId) {
    wait_until(
        BOUND,
        format_args!("{world} on the surface {surface}"),
        async {
            loop {
                let surfaces = list.list_surfaces().await.unwrap().surfaces;
                let mut found = surfaces
                    .iter()
                    .filter(|each| each.id == surface.to_string());
                if found.any(|each| each.current_world_id == world.to_string()) {
                    return;
                }
                tokio::task::yield_now().await;
            }
        },
    )
    .await;
}

/// Waits until a client of the device that `is_device` finds is attached or not, as `is` says.
async fn wait_attached(list: &PortalClient, is_device: impl Fn(&Device) -> bool, is: bool) {
    wait_until(BOUND, format_args!("the device attached: {is}"), async {
        while !list
            .list_devices()
            .await
            .unwrap()
            .iter()
            .any(|record| is_device(record) && record.attached == is)
        {
            tokio::task::yield_now().await;
        }
    })
    .await;
}
