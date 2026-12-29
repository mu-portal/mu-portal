//! The calls of a verb on its server: it starts a server when nothing listens, and bounds each
//! wait.

use std::cell::Cell;
use std::time::Duration;

use mu_client::{ClientError, NamedWorld, PortalClient, Refusal};
use mu_config::WorldName;
use mu_core::READ_LIMIT;
use tokio::runtime::Runtime;

use crate::bootstrap::{BootstrapArgs, Place, Server};
use crate::client::Reach;

/// The answer of `call` on the server of `bootstrap`. If nothing listens, it starts a server
/// first. The start, the first list and the call share one wait. If the wait ends after the
/// call started, the server can have got it, so the text says that the server can still make
/// the change.
///
/// # Errors
///
/// The text of a failed start, a failed call, or a wait that ended.
pub fn reached<T>(
    bootstrap: &BootstrapArgs,
    call: impl AsyncFnOnce(&PortalClient) -> Result<T, ClientError>,
) -> Result<T, String> {
    let server = bootstrap.server()?;
    let reach = Reach::new(&server)?;
    let runtime = Runtime::new().map_err(|error| error.to_string())?;
    runtime.block_on(async {
        let client = server.client();
        let called = Cell::new(false);
        let steps = async {
            reach.list(&client).await?;
            called.set(true);
            call(&client).await.map_err(|error| error.to_string())
        };
        let answer = crate::client::timed(steps, server.wait, || late(&reach, called.get())).await;
        server.close().await;
        answer
    })
}

/// The text of a wait that ended. After the call started, the server can still make the change.
fn late(reach: &Reach, called: bool) -> String {
    if called {
        format!(
            "{}; the server can have got the call and can still make the change: the configuration directory of the server shows whether it did",
            reach.late()
        )
    } else {
        reach.late()
    }
}

/// The answer of `call`, a call that reaches a store, on the server of `bootstrap`. If nothing
/// listens, it starts a server first. The start and the first list share the wait of the
/// server. The call waits for the time limit of a store and the wait of the server.
///
/// # Errors
///
/// The text of a failed start, a failed call, or a wait that ended.
pub fn store_reached<T>(
    bootstrap: &BootstrapArgs,
    call: impl AsyncFnOnce(&PortalClient) -> Result<T, ClientError>,
) -> Result<T, String> {
    let (server, ()) = Reached::first(bootstrap, async |_| Ok(()))?;
    server.store_call(call)
}

/// A server that answered, for a verb that makes more than one call with a prompt between
/// them.
pub struct Reached {
    runtime: Runtime,
    client: PortalClient,
    reach: Reach,
    server: Server,
    /// The name that the person typed for the world of [`Reached::world`].
    typed: Option<WorldName>,
}

/// The text of `error`, the failure of a call for the listed world that a person typed as
/// `name`. A server that no longer lists the world answers `not_found`, and its message can
/// hold the id of the world. So the text for that refusal names the world by `name` and holds
/// no text of the server. Each other failure keeps its text.
#[must_use]
pub fn failure_for(name: &str, error: &ClientError) -> String {
    match error {
        ClientError::Refused {
            refusal: Refusal::NotFound,
            ..
        } => format!("{name}: the server no longer lists this world"),
        other => other.to_string(),
    }
}

impl Drop for Reached {
    fn drop(&mut self) {
        self.runtime.block_on(self.server.close());
    }
}

impl Reached {
    /// Reaches the server of `bootstrap`, and gives the answer of `call`. The start, the first
    /// list and the call share the wait of the server.
    ///
    /// # Errors
    ///
    /// The text of a failed start, a failed call, or a wait that ended.
    pub fn first<T>(
        bootstrap: &BootstrapArgs,
        call: impl AsyncFnOnce(&PortalClient) -> Result<T, ClientError>,
    ) -> Result<(Self, T), String> {
        Self::on(bootstrap.server()?, call)
    }

    /// Reaches `server` as [`Reached::first`] does.
    ///
    /// # Errors
    ///
    /// The text of a failed start, a failed call, or a wait that ended.
    pub fn on<T>(
        server: Server,
        call: impl AsyncFnOnce(&PortalClient) -> Result<T, ClientError>,
    ) -> Result<(Self, T), String> {
        let reached = Self::new(server)?;
        let answer = reached.in_the_wait(async {
            reached.reach.list(&reached.client).await?;
            call(&reached.client)
                .await
                .map_err(|error| error.to_string())
        })?;
        Ok((reached, answer))
    }

    /// Reaches the server of `bootstrap`, and gives the world that it lists under exactly the
    /// name `name`. The start and the list share the wait of the server.
    ///
    /// # Errors
    ///
    /// The text of a failed start, a failed list, or a wait that ended. For a name with no
    /// listed world, the text says so, and the verb made no call but the list.
    ///
    /// Each later [`Reached::store_call`] is a call for that world. If the server refuses one
    /// because it no longer lists the world, the text is the one of [`failure_for`] with `name`.
    pub fn world(
        bootstrap: &BootstrapArgs,
        name: &WorldName,
    ) -> Result<(Self, NamedWorld), String> {
        let mut reached = Self::new(bootstrap.server()?)?;
        let world = reached
            .in_the_wait(reached.reach.named(&reached.client, name.as_str()))?
            .ok_or_else(|| format!("{name}: the server lists no world of this name"))?;
        reached.typed = Some(name.clone());
        Ok((reached, world))
    }

    /// The way to `server` and a client on it, before the first call.
    fn new(server: Server) -> Result<Self, String> {
        let reach = Reach::new(&server)?;
        let runtime = Runtime::new().map_err(|error| error.to_string())?;
        // The client starts its connection task on the runtime that it is made in.
        let client = {
            let _entered = runtime.enter();
            server.client()
        };
        Ok(Self {
            runtime,
            client,
            reach,
            server,
            typed: None,
        })
    }

    /// The answer of `steps`, the start and the first calls, within the wait of the server.
    fn in_the_wait<T>(&self, steps: impl Future<Output = Result<T, String>>) -> Result<T, String> {
        self.runtime
            .block_on(crate::client::timed(steps, self.server.wait, || {
                self.late()
            }))
    }

    /// The answer of `call`, a call with no bound of its own: `call` gets the wait of the
    /// server, and bounds each step with it.
    ///
    /// # Errors
    ///
    /// The text of a failed call.
    pub fn unbounded<T>(
        &self,
        call: impl AsyncFnOnce(&PortalClient, Duration) -> Result<T, String>,
    ) -> Result<T, String> {
        self.runtime.block_on(call(&self.client, self.server.wait))
    }

    /// Whether the server is on another machine that this device joined.
    #[must_use]
    pub const fn is_joined(&self) -> bool {
        matches!(self.server.place, Place::Joined(_))
    }

    /// The text of a wait for an answer that ended.
    #[must_use]
    pub fn late(&self) -> String {
        self.reach.late()
    }

    /// The answer of `call`, a call that reaches a store. It waits for the time limit of a
    /// store and the wait of the server.
    ///
    /// # Errors
    ///
    /// The text of a failed call, or of a wait that ended.
    pub fn store_call<T>(
        &self,
        call: impl AsyncFnOnce(&PortalClient) -> Result<T, ClientError>,
    ) -> Result<T, String> {
        let text = |error: ClientError| match &self.typed {
            Some(name) => failure_for(name.as_str(), &error),
            None => error.to_string(),
        };
        self.runtime.block_on(crate::client::timed(
            async { call(&self.client).await.map_err(text) },
            READ_LIMIT + self.server.wait,
            || late(&self.reach, true),
        ))
    }
}
