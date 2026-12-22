//! The API of `mu` over the TLS of the spike: the router of `mu-server` behind a TCP listener, and
//! the client of `mu-client` over a transport.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::Request;
use axum::middleware::{Next, from_fn};
use futures::future::BoxFuture;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::service::TowerToHyperService;
use mu_client::{ApiStream, ApiTransport, OpenError};
use mu_core::world::DirSnapshot;
use mu_core::{MemoryJournal, Portal};
use mu_server::service::Shown;
use mu_server::store::{Opened, Store};
use mu_server::{Control, Identity, PortalApi, WorldRecipe};
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ServerConfig};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};
use tokio_rustls::{TlsAcceptor, TlsConnector};

use crate::{Form, PublicKey};

/// The version that the server of the spike reports, so that the client can name its answer.
pub const VERSION: &str = "mldsa-handshake";

/// One call that the server got.
#[derive(Debug)]
pub struct Call {
    pub path: String,
    pub http: String,
    /// The key of the device that sent the call.
    pub device: PublicKey,
}

/// The real API router of `mu`, with no world. The sender ends each open stream.
pub fn router() -> (axum::Router, watch::Sender<bool>) {
    let journal = Arc::new(MemoryJournal::new(16).expect("a journal"));
    let portal = Portal::start(journal, Vec::new(), Vec::new());
    let Opened { store, .. } = Store::open(
        None,
        DirSnapshot::default(),
        Box::new(|_| Ok(())),
        Box::new(|_| {}),
    )
    .expect("an empty configuration");
    let identity = Identity {
        version: VERSION.to_owned(),
        ..Identity::default()
    };
    let (stop, stopping) = watch::channel(false);
    let api = PortalApi::new(
        portal,
        "spike".to_owned(),
        stopping,
        Arc::new(store),
        Arc::new(WorldRecipe::offline()),
        Shown {
            config_dir: None,
            journal: "memory".to_owned(),
        },
        Arc::new(Control::new(
            identity,
            Box::new(|| Box::pin(async { Ok(()) })),
        )),
    );
    (api.router(), stop)
}

/// Serves `router` on one connection. It reads the key of the device from the handshake first, and
/// reports each call with that key.
async fn serve_one(
    form: Form,
    acceptor: TlsAcceptor,
    tcp: TcpStream,
    router: axum::Router,
    calls: mpsc::UnboundedSender<Call>,
) -> io::Result<()> {
    let tls = acceptor.accept(tcp).await?;
    let device = PublicKey::of_peer(form, tls.get_ref().1)
        .ok_or_else(|| io::Error::other("the device showed no key"))?;
    let router = router.layer(from_fn(move |request: Request, next: Next| {
        let _ = calls.send(Call {
            path: request.uri().path().to_owned(),
            http: format!("{:?}", request.version()),
            device: device.clone(),
        });
        next.run(request)
    }));
    hyper_util::server::conn::auto::Builder::new(TokioExecutor::new())
        .http2_only()
        .serve_connection(TokioIo::new(tls), TowerToHyperService::new(router))
        .await
        .map_err(io::Error::other)
}

/// Serves `router` on each connection of `listener`.
pub async fn serve(
    form: Form,
    listener: TcpListener,
    config: Arc<ServerConfig>,
    router: axum::Router,
    calls: mpsc::UnboundedSender<Call>,
) {
    let acceptor = TlsAcceptor::from(config);
    while let Ok((tcp, _)) = listener.accept().await {
        let one = serve_one(form, acceptor.clone(), tcp, router.clone(), calls.clone());
        tokio::spawn(async move {
            if let Err(error) = one.await {
                eprintln!("connection: {error}");
            }
        });
    }
}

/// The transport over TCP with the TLS of the spike.
pub struct TlsTransport {
    pub address: SocketAddr,
    pub config: Arc<ClientConfig>,
}

impl ApiTransport for TlsTransport {
    fn name(&self) -> &'static str {
        "tls"
    }

    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
        let connector = TlsConnector::from(Arc::clone(&self.config));
        let address = self.address;
        Box::pin(async move {
            let open = async {
                let tcp = TcpStream::connect(address).await?;
                connector.connect(ServerName::from(address.ip()), tcp).await
            };
            match open.await {
                Ok(tls) => Ok(Box::new(tls) as Box<dyn ApiStream>),
                Err(error) => Err(OpenError::new(format!("tls to {address} failed"), error)),
            }
        })
    }
}
