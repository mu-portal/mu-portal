//! The pictures that the lines of a game name, on the binary.

use std::net::TcpListener;
use std::time::SystemTime;

use mu_client::ClientError;
use mu_core::SETTINGS_APPLIED;
use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_model::{PictureFailure, PictureResult};
use mu_proto::{Event, EventKind};
use mu_server::images::Picture;
use mu_server::images::store::Store;
use support::process::{BOUND, ServerBuilder, Session, named, wait_until};
use support::{ConfigDir, connected, driven, reload};
use tempfile::TempDir;

mod support;

use support::SendText as _;

const ARIA: &str = "alpha/aria";
const CHARACTER: &str = "characters/alpha/aria.toml";
const OFF: &str = "autoconnect = true\n";
const FETCH: &str = "autoconnect = true\n[images]\nmode = \"fetch\"\n";
const URL: &str = "https://example.com/aria.png";

/// A connected `alpha/aria` on a fake game of `script`, with the character file `character`.
struct World {
    game: ScriptedGame,
    dir: ConfigDir,
    cache: TempDir,
    session: Session,
    _listening: Listening,
}

impl World {
    async fn new(script: Script, character: &str) -> Self {
        let cache = tempfile::tempdir().unwrap();
        Self::with(script, character, cache, &[]).await
    }

    /// A world whose game sends `url`, with the pictures on and the variables `env` of the
    /// server. The directory `cache` is its `XDG_CACHE_HOME`.
    async fn sends(url: &str, cache: TempDir, env: &[(&str, &str)]) -> Self {
        let script = Script::new().send(format!("{url}\r\n"));
        Self::with(script, FETCH, cache, env).await
    }

    async fn with(script: Script, character: &str, cache: TempDir, env: &[(&str, &str)]) -> Self {
        let game = ScriptedGame::new(script);
        let listening = game.listen().await.unwrap();
        let dir = ConfigDir::tcp_world(listening.addr().port(), character);
        let builder = ServerBuilder::new()
            .arg("--config")
            .arg(dir.path())
            .env("XDG_CACHE_HOME", Some(cache.path()));
        let server = env
            .iter()
            .fold(builder, |builder, (name, value)| {
                builder.env(*name, Some(*value))
            })
            .start()
            .await;
        server.up(ARIA).await;
        connected(&game, 1).await;
        Self {
            game,
            dir,
            cache,
            session: Session::on(server),
            _listening: listening,
        }
    }

    /// Writes `character` to the file of `alpha/aria`, reloads, and waits until the session has
    /// the new settings. The reload answers before that.
    async fn change(mut self, character: &str) -> Self {
        self.dir = self.dir.file(CHARACTER, character);
        let output = reload(self.session.server.socket()).await;
        assert!(output.status.success(), "{}", support::stderr(&output));
        let applied = |event: &Event| event.world == ARIA && event.text == SETTINGS_APPLIED;
        self.session.until("the new settings", applied).await;
        self
    }

    /// Reads the journal again from its start.
    fn replayed(mut self) -> Self {
        self.session = Session::on(self.session.server);
        self
    }

    async fn line(&mut self, text: &str) -> Event {
        self.session.line(ARIA, text).await
    }

    /// Asks for the picture of the line `url`.
    async fn picture(
        &mut self,
        url: &str,
    ) -> Result<Result<mu_proto::Image, mu_proto::ImageFailure>, ClientError> {
        let seq = self.line(url).await.seq;
        self.session.client.image(seq, url).await
    }

    /// Asks for the picture of the line `url` through a core of the screen rules and its driver.
    async fn through_the_core(&mut self, url: &str) -> PictureResult {
        let seq = self.line(url).await.seq;
        let (core, mut changes) = driven(self.session.server.client());
        assert!(core.ask_picture(seq, url.to_owned()));
        wait_until(BOUND, "the answer for the picture", async {
            while core.snapshot().pictures == 0 {
                changes.recv().await.expect("a change");
            }
        })
        .await;
        core.take_pictures().remove(0).result
    }
}

/// A game that says [`URL`] after it got the line `go`.
fn says_url() -> Script {
    Script::new().wait_for("go\r\n").send(format!("{URL}\r\n"))
}

#[tokio::test]
async fn an_event_names_its_picture() {
    let text = format!("Image: {URL}");
    let mut world = World::new(Script::new().send(format!("{text}\r\n")), FETCH).await;
    assert_eq!(world.line(&text).await.image_urls, [URL]);
}

#[tokio::test]
async fn no_picture_with_the_mode_off() {
    let mut world = World::new(Script::new().send(format!("{URL}\r\n")), OFF).await;
    assert_eq!(world.line(URL).await.image_urls, Vec::<String>::new());
}

#[tokio::test]
async fn no_pictures_make_no_file() {
    let mut world = World::new(Script::new().send(format!("{URL}\r\n")), OFF).await;
    world.line(URL).await;
    let files = std::fs::read_dir(world.cache.path()).unwrap().count();
    assert_eq!(files, 0);
}

#[tokio::test]
async fn a_sent_line_names_no_picture() {
    let mut world = World::new(Script::new(), FETCH).await;
    let text = format!("say {URL}");
    world.session.client.send_text(ARIA, &text).await.unwrap();
    let sent = world
        .session
        .until("the sent line", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT && event.text == text
        })
        .await;
    assert_eq!(sent.image_urls, Vec::<String>::new());
}

#[tokio::test]
async fn a_row_of_the_hidden_list_names_no_picture() {
    let who = "[names.who]\ncommand = \"WHO\"\nfirst = '^Players'\nrow = '^(\\S+)'\n\
               last = '^End'\nauto = false\n";
    let reply = format!("Players\r\n{URL}\r\nEnd\r\n");
    let script = Script::new().wait_for("WHO\r\n").send(reply);
    let mut world = World::new(script, &format!("{FETCH}{who}")).await;
    world
        .session
        .client
        .refresh_player_names(&named(&world.session.client, ARIA).await)
        .await
        .unwrap();
    let row = world.line(URL).await;
    assert_eq!(
        (row.streams, row.image_urls),
        (vec!["__player_names".to_owned()], Vec::<String>::new())
    );
}

#[tokio::test]
async fn a_replay_uses_the_setting_of_now() {
    let mut world = World::new(Script::new().send(format!("{URL}\r\n")), OFF).await;
    world.line(URL).await;
    let mut world = world.change(FETCH).await.replayed();
    assert_eq!(
        (world.line(URL).await.image_urls, world.game.connects()),
        (vec![URL.to_owned()], 1)
    );
}

#[tokio::test]
async fn a_reload_turns_the_images_on() {
    let mut world = World::new(says_url(), OFF).await.change(FETCH).await;
    let sent = world.session.client.send_text(ARIA, "go");
    wait_until(BOUND, "answer of the send", sent).await.unwrap();
    assert_eq!(
        (world.line(URL).await.image_urls, world.game.connects()),
        (vec![URL.to_owned()], 1)
    );
}

/// The text of the failure for an address that is not public.
const NOT_PUBLIC: &str = "the address of the host is not public";

#[tokio::test]
async fn the_binary_refuses_a_local_address() {
    let url = "https://127.0.0.1/a.png";
    let mut world = World::sends(url, tempfile::tempdir().unwrap(), &[]).await;
    let failure = world.picture(url).await.unwrap().unwrap_err();
    assert_eq!(
        (failure.reason.as_str(), failure.can_retry),
        (NOT_PUBLIC, false)
    );
}

#[tokio::test]
async fn the_binary_refuses_a_local_name_and_uses_no_proxy() {
    let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
    proxy.set_nonblocking(true).unwrap();
    let proxy_url = format!("http://{}", proxy.local_addr().unwrap());
    let proxies =
        ["HTTPS_PROXY", "https_proxy", "ALL_PROXY"].map(|name| (name, proxy_url.as_str()));
    // A list of hosts without the proxy in the environment of the test would hide the proxy.
    let env = [proxies.as_slice(), &[("NO_PROXY", ""), ("no_proxy", "")]].concat();
    let url = "https://localhost/a.png";
    let mut world = World::sends(url, tempfile::tempdir().unwrap(), &env).await;
    let failure = world.picture(url).await.unwrap().unwrap_err();
    assert_eq!(failure.reason, NOT_PUBLIC);
    assert!(proxy.accept().is_err(), "the server connected to the proxy");
}

#[tokio::test]
async fn a_call_after_the_mode_went_off() {
    let mut world = World::sends(URL, tempfile::tempdir().unwrap(), &[]).await;
    let seq = world.line(URL).await.seq;
    let world = world.change(OFF).await;
    let error = world.session.client.image(seq, URL).await.unwrap_err();
    assert_eq!(
        (error.code_name(), error.message()),
        ("failed_precondition", "alpha/aria: images.mode is \"off\"")
    );
}

/// A world whose game sends `https://localhost/a.png`, and the picture that the file keeps for
/// it. The server refuses the address of this URL, so only the file can give the picture.
async fn with_kept_picture() -> (World, &'static str, Picture) {
    let url = "https://localhost/a.png";
    let picture = Picture::new(b"the bytes of a picture".to_vec(), 3, 2);
    let cache = tempfile::tempdir().unwrap();
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    Store::new(cache.path().join("mu/images.db")).add(
        url,
        &picture,
        i64::try_from(now.as_millis()).unwrap(),
    );
    (World::sends(url, cache, &[]).await, url, picture)
}

#[tokio::test]
async fn the_binary_gives_a_kept_picture() {
    let (mut world, url, picture) = with_kept_picture().await;
    let image = world.picture(url).await.unwrap().unwrap();
    assert_eq!(
        (image.content_id, image.width, image.height, image.png),
        (picture.content_id, 3, 2, picture.png)
    );
}

#[tokio::test]
async fn the_core_gives_a_picture_of_the_server() {
    let (mut world, url, picture) = with_kept_picture().await;
    let expected = mu_model::Picture {
        content_id: picture.content_id,
        width: picture.width,
        height: picture.height,
        png: picture.png,
    };
    assert_eq!(
        world.through_the_core(url).await,
        PictureResult::Picture(expected)
    );
}

#[tokio::test]
async fn the_core_gives_the_reason_of_the_server() {
    let url = "https://127.0.0.1/a.png";
    let mut world = World::sends(url, tempfile::tempdir().unwrap(), &[]).await;
    let expected = PictureFailure {
        reason: NOT_PUBLIC.to_owned(),
        can_retry: false,
    };
    assert_eq!(
        world.through_the_core(url).await,
        PictureResult::Failure(expected)
    );
}
