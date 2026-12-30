//! A slow connect step, for a test run only. The feature `slow-connect` compiles it.
//!
//! A game sees a connection before the server has the world as connected. A test that acts in
//! that gap passes on a fast machine and fails now and then on a loaded one. The delay makes the
//! gap wide, so such a test fails in one run.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use futures::future::BoxFuture;
use mu_core::{ByteStream, Transport, WorldName};

/// How much longer each connect takes.
const DELAY: Duration = Duration::from_millis(100);

/// A [`Transport`] that holds back each connection of another one for [`DELAY`].
pub(crate) struct Slow(pub(crate) Arc<dyn Transport>);

impl Transport for Slow {
    fn connect(&self, world: &WorldName) -> BoxFuture<'static, io::Result<Box<dyn ByteStream>>> {
        let connect = self.0.connect(world);
        Box::pin(async move {
            let stream = connect.await?;
            tokio::time::sleep(DELAY).await;
            Ok(stream)
        })
    }
}
