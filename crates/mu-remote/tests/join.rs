//! `Joining` against a server of the test, over real iroh endpoints on this machine and with no
//! relay.

use std::sync::Arc;
use std::time::Duration;

use iroh::SecretKey;
use mu_config::DeviceName;
use mu_identity::endpoint::{self, Sockets};
use mu_identity::key::PrivateKey;
use mu_identity::link::Link;
use mu_identity::message::{self, FromDevice, FromServer};
use mu_identity::relays::Relays;
use mu_identity::tls::{self, pairing_config};
use mu_identity::token::Token;
use mu_remote::join::{JoinError, Joining, Named};

/// How long the device waits for the server.
const WAIT: Duration = Duration::from_secs(30);

#[tokio::test]
async fn a_pairing_that_ends_during_the_question_for_a_name() {
    let relays = Relays::Named(Vec::new());
    let server = endpoint::serve(&SecretKey::generate(), &relays, None, Sockets::Loopback)
        .await
        .unwrap();
    endpoint::reachable(&server, &relays).await;
    let key = PrivateKey::generate().unwrap();
    let link = Link {
        server: key.public().hash(),
        reach: endpoint::reach_of_link(&server, &relays),
        token: Token::generate().unwrap(),
        name: DeviceName::new("desk").unwrap(),
    };
    let one_question = async {
        let connection = server.accept().await.unwrap().await.unwrap();
        let (send, receive) = connection.accept_bi().await.unwrap();
        let config = Arc::new(pairing_config(&key).unwrap());
        let stream = tokio::io::join(receive, send);
        let mut stream = tls::accept(stream, config, || None).await.unwrap().stream;
        let _: FromDevice = message::read(&mut stream).await.unwrap();
        message::write(&mut stream, &FromServer::NameInUse)
            .await
            .unwrap();
        (connection, stream)
    };
    let device = PrivateKey::generate().unwrap();
    let name = DeviceName::new("laptop").unwrap();
    let start = Joining::start(&device, &link, &name, WAIT);
    let (dropped, started) = tokio::join!(one_question, start);
    let (mut joining, named) = started.unwrap();
    assert_eq!(named, Named::InUse);

    drop(dropped);
    // The first failure can come from the read. After it, the device knows of the end, so the
    // write of the second call fails.
    for call in ["first", "second"] {
        let error = joining.rename(&name).await.unwrap_err();
        assert!(matches!(error, JoinError::OldLink), "{call}: {error}");
    }
    joining.close().await;
}
