//! The contract of a hook: what holds for each [`Hook`].

use mu_core::world::{LayerOrigin, Script};
use mu_core::{Hook, HookAction, LuaHost, Note, Origin, PlayerLine, ResolvedWorld};

/// Calls each method of `hook` with the empty line, a line of 8 KiB and a line with characters
/// of 4 bytes, for each origin of a line from the player. After each connect, the same line
/// gives the same action.
fn contract(hook: &impl Hook) {
    let lines = [
        String::new(),
        "x".repeat(8 * 1024),
        "\u{1f600} \u{10348}".to_owned(),
    ];
    for text in &lines {
        hook.on_connect();
        let from_game = hook.on_game_line(text);
        hook.on_connect();
        assert_eq!(hook.on_game_line(text), from_game);
        for origin in [Origin::Player, Origin::Script, Origin::System] {
            let line = PlayerLine { text, origin };
            hook.on_connect();
            let from_player = hook.on_player_line(line, &mut Vec::new());
            hook.on_connect();
            let again = hook.on_player_line(line, &mut Vec::new());
            assert_eq!(again, from_player, "{origin:?}");
        }
        hook.on_connect();
        let idle = hook.on_idle(text, &mut Vec::new());
        hook.on_connect();
        assert_eq!(hook.on_idle(text, &mut Vec::new()), idle);
    }
}

struct Defaults;

impl Hook for Defaults {}

/// Gags each empty line from the game, and refuses each long line from the player and each long
/// anti-idle line.
struct Picky;

impl Hook for Picky {
    fn on_game_line(&self, line: &str) -> HookAction {
        if line.is_empty() {
            HookAction::Gag
        } else {
            HookAction::Pass
        }
    }

    fn on_player_line(&self, line: PlayerLine<'_>, notes: &mut Vec<Note>) -> HookAction {
        notes.clear();
        if line.text.len() > 100 {
            HookAction::Refuse {
                text: "too long".to_owned(),
            }
        } else {
            HookAction::Pass
        }
    }

    fn on_idle(&self, line: &str, notes: &mut Vec<Note>) -> HookAction {
        notes.clear();
        if line.len() > 100 {
            HookAction::Refuse {
                text: "too long".to_owned(),
            }
        } else {
            HookAction::Pass
        }
    }
}

#[test]
fn the_contract_holds_for_a_hook_with_the_defaults() {
    contract(&Defaults);
}

#[test]
fn the_contract_holds_for_a_test_hook() {
    contract(&Picky);
}

/// A script that changes a short line, and runs with no end on a long one, which turns it off.
/// Its idle function does the same to the anti-idle line.
const SCRIPT: &str = "mu.on_input(function(line, origin)
    if #line > 100 then while true do end end
    return origin .. ' ' .. line
end)
mu.on_idle(function(line)
    if #line > 100 then while true do end end
    return 'idle ' .. line
end)";

#[test]
fn the_contract_holds_for_a_lua_host() {
    let world = ResolvedWorld {
        scripts: vec![Script {
            name: "a".to_owned(),
            origin: LayerOrigin::File("scripts/global/a.lua".to_owned()),
            text: SCRIPT.as_bytes().to_vec(),
        }],
        ..ResolvedWorld::new("alpha/aria".parse().unwrap())
    };
    let (host, notes) = LuaHost::load(
        &world,
        &mu_core::IdCell::fixed(world.name.clone(), mu_core::Ulid::nil()),
    );
    assert_eq!(notes, []);
    contract(&host);
}
