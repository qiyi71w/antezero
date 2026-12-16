//! The first shop's Buffoon Pack. The game picks between its two art
//! variants with an unseeded `math.random(1, 2)`, which draws from Lua's
//! global generator as the shop's last seeded draw left it, after the
//! unseeded draws of the cards made since (three for each new card, one for
//! each card that materializes). The simulator deals the same variant.
//!
//! A fixed set of games is played with the test policy up to the first shop,
//! skipping every blind whose tag acts on the shop (a free joker, or an
//! edition for one). [`VARIANTS`] holds the variant the game dealt in each,
//! as the oracle recorded it; the simulator alone is checked against it on
//! every platform. Against the real game
//! (`cargo test -p oracle --test first_shop_pack -- --include-ignored`) the
//! same games are played in both engines, and the shops cover every kind of
//! last seeded draw: a shop joker's edition (with and without an edition
//! dealt), a Tarot's, Planet's or Spectral's pick, a resampled pick and a
//! joker a tag created.

use oracle::Oracle;
use oracle::command::{Command, Start};
use oracle::policy::Policy;
use serde_json::Value;
use sim::actions::Action;
use sim::data::{Back, TagKind};
use sim::game::{Game, Phase};
use sim::{AnyCard, Kind, Stake, num};

/// Games with seeds of their own.
const OWN_SEEDS: u64 = 240;
/// Games whose small and big blinds both give a free joker for skipping.
const FREE_JOKER_SEEDS: u64 = 24;
/// Ghost Deck games whose first shop offers a Spectral card second.
const SPECTRAL_SEEDS: u64 = 6;
const MAX_STEPS: usize = 200;

/// The Buffoon Pack variant the game dealt in the first shop of each game
/// (`1` or `2`), `-` where the game ended before it; the free-joker games
/// and the Spectral ones follow the others.
const VARIANTS: &str = concat!(
	"-211--1-12-1-12222---212221-22211--2--12111121211-1212222-22",
	"--11-121-111-1----2-2-221--111-1---11--21211-2-22222-12-1--1",
	"2-12-2-121-1111211222111121121--21--122-222112-1-2-1-2221-2-",
	"1-2-2--2-211121-21-11-212-11122112222-22-212111111122-111121",
	"--1--2---2--2-------12--122121",
);

/// What the policy skips a blind for.
fn acts_on_the_shop(tag: TagKind) -> bool {
	matches!(
		tag,
		TagKind::Uncommon
			| TagKind::Rare
			| TagKind::Foil
			| TagKind::Holo
			| TagKind::Polychrome
			| TagKind::Negative
	)
}

/// The start of game `n`.
fn start(n: u64) -> (String, Back, Stake) {
	let backs: Vec<Back> = Back::simulated().collect();
	if n < OWN_SEEDS {
		let back = num::pick_of(&backs, n);
		let decks = u64::try_from(backs.len()).expect("a few decks");
		let stake = num::pick_of(&Stake::ALL, n / decks);
		return (format!("PACK{n:04}"), back, stake);
	}
	let k = n - OWN_SEEDS;
	if k < FREE_JOKER_SEEDS {
		let free = |t: Option<TagKind>| matches!(t, Some(TagKind::Uncommon | TagKind::Rare));
		let seed = (0..)
			.map(|i| format!("FREE{i:04}"))
			.filter(|s| {
				let g = Game::new_run(s, Back::Red, Stake::White);
				free(g.blind_select.skip_tags.small) && free(g.blind_select.skip_tags.big)
			})
			.nth(usize::try_from(k).expect("a small index"))
			.expect("seeds go on");
		let stake = if k.is_multiple_of(2) {
			Stake::White
		} else {
			Stake::Gold
		};
		return (seed, Back::Red, stake);
	}
	let k = k - FREE_JOKER_SEEDS;
	let seed = (0..10_000)
		.map(|i| format!("SP{k:02}{i:04}"))
		.find(|s| {
			let mut g = Game::new_run(s, Back::Ghost, Stake::Gold);
			to_first_shop(n, &mut g).is_some()
				&& matches!(
					g.areas.shop_jokers.get(1),
					Some(AnyCard::Card(c)) if matches!(c.kind, Kind::Spectral(_))
				)
		})
		.expect("one of the first 10,000 seeds has such a shop");
	(seed, Back::Ghost, Stake::Gold)
}

/// The commands of game `n` up to its first shop, played in `g`, or `None`
/// if the game ends first.
fn to_first_shop(n: u64, g: &mut Game) -> Option<Vec<Command>> {
	let mut policy = Policy::for_game(n, 0.0);
	let mut commands = Vec::new();
	for _ in 0..MAX_STEPS {
		let tag = g
			.blind_select
			.on_deck
			.and_then(|s| g.blind_select.skip_tags.of(s));
		let skip = g.flow.phase == Phase::BlindSelect
			&& tag.is_some_and(acts_on_the_shop)
			&& g.check(Action::SkipBlind).is_ok();
		let command = if skip {
			Command::Act(Action::SkipBlind)
		} else {
			policy.next(g)?
		};
		command
			.apply(g)
			.unwrap_or_else(|e| panic!("game {n}: {command} is refused: {e}"));
		commands.push(command);
		if g.shop.first_buffoon {
			return Some(commands);
		}
		if g.flow.phase == Phase::GameOver {
			return None;
		}
	}
	None
}

/// The variant of the simulator's first Buffoon Pack (`1` or `2`).
fn sim_variant(g: &Game) -> char {
	let first = g.areas.shop_boosters.first().map(|c| c.kind);
	match first {
		Some(Kind::Booster(b)) => variant(b.key()),
		other => panic!("the first shop's first pack is {other:?}"),
	}
}

fn variant(key: &str) -> char {
	match key {
		"p_buffoon_normal_1" => '1',
		"p_buffoon_normal_2" => '2',
		_ => panic!("the first shop's first pack is {key}"),
	}
}

fn games() -> u64 {
	OWN_SEEDS + FREE_JOKER_SEEDS + SPECTRAL_SEEDS
}

#[test]
fn the_first_shop_deals_the_buffoon_variant_the_game_dealt() {
	let mut got = String::new();
	for n in 0..games() {
		let (seed, back, stake) = start(n);
		let mut g = Game::new_run(&seed, back, stake);
		got.push(to_first_shop(n, &mut g).map_or('-', |_| sim_variant(&g)));
	}
	assert_eq!(got.len(), VARIANTS.len(), "one variant per game");
	let wrong: Vec<String> = got
		.chars()
		.zip(VARIANTS.chars())
		.enumerate()
		.filter(|(_, (a, b))| a != b)
		.map(|(n, (a, b))| format!("game {n}: {a} for the game's {b}"))
		.collect();
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
	for v in ['1', '2'] {
		assert!(got.contains(v), "no first shop dealt variant {v}");
	}
}

/// The class of the last seeded draw before the pack: the stream it came
/// from, without the ante. The shop's mark follows both packs, and only the
/// second draws from a stream (`shop_pack`).
fn last_draw(trace: &Value) -> String {
	let lines: Vec<&str> = trace
		.as_array()
		.expect("a trace")
		.iter()
		.filter_map(Value::as_str)
		.collect();
	let shop = lines
		.iter()
		.position(|l| l.ends_with(" shop_populate"))
		.expect("the shop was populated");
	let key = lines[..shop]
		.iter()
		.rev()
		.filter_map(|l| l.split_once(" rng ").map(|(_, k)| k))
		.find(|k| !k.starts_with("shop_pack"))
		.expect("a seeded draw in the shop");
	if key.contains("_resample") {
		return "resample".to_string();
	}
	key.trim_end_matches(|c: char| c.is_ascii_digit())
		.to_string()
}

#[test]
#[ignore = "needs the game's lua51.dll; run with --include-ignored"]
fn the_first_shop_deals_the_same_buffoon_variant_as_the_game() {
	let mut o = Oracle::require();
	let mut variants = String::new();
	let mut wrong = Vec::new();
	let mut classes: Vec<(String, usize)> = Vec::new();
	for n in 0..games() {
		let (seed, back, stake) = start(n);
		let mut g = Game::new_run(&seed, back, stake);
		let Some(commands) = to_first_shop(n, &mut g) else {
			variants.push('-');
			continue;
		};
		let begin = Start {
			seed: &seed,
			back,
			stake,
		};
		let mut reply = o
			.command(&begin.to_lua())
			.expect("the oracle starts the run");
		for command in &commands {
			reply = o
				.command(&command.to_lua())
				.unwrap_or_else(|e| panic!("game {n}: the oracle fails {command}: {e}"));
		}
		let j: Value = serde_json::from_str(&reply).expect("a JSON state");
		let theirs = variant(j["shop_booster"][0]["key"].as_str().expect("a pack key"));
		let ours = sim_variant(&g);
		variants.push(theirs);
		let mut class = last_draw(&j["trace"]);
		if class == "edisho" {
			let dealt = j["shop_jokers"][1]["edition"].as_str().is_some();
			class.push_str(if dealt {
				" (edition dealt)"
			} else {
				" (no edition)"
			});
		}
		println!(
			"game {n} {seed} {back:?} {stake:?}: game {theirs}, simulator {ours}, last draw {class}"
		);
		if theirs != ours {
			wrong.push(format!("game {n} ({seed}): {ours} for the game's {theirs}"));
		}
		match classes.iter_mut().find(|(c, _)| *c == class) {
			Some((_, count)) => *count += 1,
			None => classes.push((class, 1)),
		}
	}
	println!("variants: {variants}");
	println!("last draws: {classes:?}");
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
	assert_eq!(variants, VARIANTS, "the recorded variants are the game's");
	for class in [
		"edisho (no edition)",
		"edisho (edition dealt)",
		"Tarotsho",
		"Planetsho",
		"Spectralsho",
		"resample",
		"edirta",
		"ediuta",
	] {
		assert!(
			classes.iter().any(|(c, _)| c == class),
			"no first shop whose last seeded draw is {class}"
		);
	}
}
