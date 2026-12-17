//! The pictures that the lines of a game name, on the binary.

use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_proto::{Event, EventKind};
use support::process::{BOUND, ServerBuilder, Session, wait_until};
use support::{ConfigDir, connected, reload};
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
        let game = ScriptedGame::new(script);
        let listening = game.listen().await.unwrap();
        let dir = ConfigDir::tcp_world(listening.addr().port(), character);
        let cache = tempfile::tempdir().unwrap();
        let server = ServerBuilder::new()
            .arg("--config")
            .arg(dir.path())
            .env("XDG_CACHE_HOME", Some(cache.path()))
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

    /// Writes `character` to the file of `alpha/aria`, and reloads.
    async fn change(mut self, character: &str) -> Self {
        self.dir = self.dir.file(CHARACTER, character);
        let output = reload(self.session.server.socket()).await;
        assert!(output.status.success(), "{}", support::stderr(&output));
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
        .refresh_player_names(ARIA)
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
