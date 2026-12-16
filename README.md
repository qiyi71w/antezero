# AnteZero

An AI that plays Balatro. It includes a fast Rust simulator matching the real
game (v1.0.1o), a neural network trained to play all 15 decks and 8 stakes,
and a mod so you can watch it play your copy of the game.

Playing purely on instinct (no lookahead search), it wins about 94% of White
Stake runs and 12% of Gold Stake runs.

Not affiliated with LocalThunk or Playstack. You need your own copy of the
game. Download the trained model from the
[releases page](https://github.com/namecallfilter/antezero/releases/latest).

## About this fork

This fork of [namecallfilter/antezero](https://github.com/namecallfilter/antezero)
is the simulator and trainer of
[JimboMind](https://github.com/qiyi71w/JimboMind). It starts from upstream
commit `4475dad` and changes how training games get their seeds: a seed index
(what the training envs count through) now always maps to a training seed.
Seeds whose SHA-256 (of their UTF-8 bytes) starts with a byte below `0x10`,
about 1 in 16, are held out for evaluation. The training configs are
unchanged. A seed passed as a string is played as given, and a start point
replayed with `start_reseed: false` keeps the seed of its recording.

- `antezero_sim.balatro_seed_from_index(i)` is the seed that index `i` starts.
  For about 15 in 16 indices it is upstream's seed; for the others it is the
  next block of eight characters in the same derivation that is a training
  seed.
- `python -m antezero_agent.train_seeds out.json [--seed S] [--count N]`
  writes the seeds of the first `N` indices of a run with `seed: S` as a
  versioned sample.
- `BalatroCoreEnv.game()` is a copy of the game being played, as a `Game`
  (its `state_json`, `legal_codes` and so on), for a projection of what the
  player can see.
- `BalatroCoreEnv.resample_hidden_into(seed, obs, sel, mask, specs, hctx)`
  resamples what a player cannot know (`Game.resample_hidden`) in place and
  writes the five arrays again, for hidden-information checks: with
  `obs_hide_face_down` they should not change.
- `BalatroCoreEnv.reset_game_into(game, obs, sel, mask, specs, hctx,
  jokers_reordered=False)` starts an episode in a copy of a `Game` at a
  decision point (another env's `game()`, or one loaded with
  `Game.load_state`), for search from a rebuilt position; `jokers_reordered`
  says the last action was a joker reorder, which leaves no second one legal.
  `BalatroCoreEnv.clone()` (and `copy.copy`) copies an env at the same point
  of the same episode, which then goes on independently.
- `Game.last_hand` is the last hand's `(score, chips, mult, blind chips)`,
  which the `BalatroCoreEnv` observation shows. A state dump does not hold
  them, so `Game.load_state` leaves them 0; set them to what the player saw.
- The `BalatroCoreEnv` observation shows the ante's voucher only once a shop
  has shown it (upstream showed it from the start of the ante, before the
  player can know it), as the learning observation of `Game.encode` does.
- The `BalatroCoreEnv` observation shows a Stone card without a rank or suit:
  its rank and suit columns are 0, its chips leave out the rank's, and the
  deck view sorts it by what it shows (upstream showed the rank and suit it
  was dealt, which for a Stone card from Marble Joker the player never sees),
  as `Game.encode` does.
- The first shop's Buffoon Pack comes in the art variant the unmodified game
  deals (`p_buffoon_normal_1` or `_2`; upstream always dealt `_1`). The game
  picks it with an unseeded `math.random(1, 2)`; the simulator follows Lua's
  global generator from the shop's last seeded draw through the cards made
  since, which moves none of the seeded streams. A mod that changes those
  unseeded draws changes the variant: with Steamodded, whose `Card:init`
  makes none, the game deals the other one in about half the first shops.

## Watch it play

Needs [Balatro](https://store.steampowered.com/app/2379780/Balatro/) on
Windows (Steam) with
[lovely](https://github.com/ethangreen-dev/lovely-injector) and
[Steamodded](https://github.com/Steamodded/smods), [uv](https://docs.astral.sh/uv/),
[Rust](https://www.rust-lang.org/tools/install), and the trained model from the
releases page. An NVIDIA (CUDA) GPU is recommended.

The bot and the released model are the
[v0.2.0 release](https://github.com/namecallfilter/antezero/releases/tag/v0.2.0).
The trainer on `master` is a newer one, with a different observation and
action layout, and the bot does not play its models yet. In a checkout of
`v0.2.0`:

```
uv sync
uv run python -m antezero_agent.bot --install antezero-v0.2.0.pt
```

Then start Balatro and, in a run, switch on "Bot plays this run" in the
options menu (Esc). The bot plays from there until you switch it off; it is
off at the start of every run. Esc, Run Info, and Options pause the bot. At a
win it waits, and plays on if you choose Endless Mode. By default, the bot
only uses items unlocked on your profile, and from when it takes over the run
won't save progress (your profile and saved run stay as they were). If you
want bot runs to count for wins, stats, unlocks, and achievements, turn on
"Bot runs count" under Mods > AnteZero > Config (where you can also adjust bot
speed and lookahead search).

## Train

From `agent/` (see `agent/README.md` and `agent/configs/README.md`):

```
uv run az-train configs/baseline_1024x64.yaml name=run1
```

## Test

```
cargo test --release
uv run --with pytest pytest agent/tests bridge/tests -q
```

## Win rates

Win rates for the released model with lookahead search turned off (~1,024 runs
per cell, 122,880 total; margin of error ~±3%). Rows are decks, columns are
stakes.

<table>
<tr><th rowspan="2">Deck</th><th colspan="8">Stake</th></tr>
<tr><th>White</th><th>Red</th><th>Green</th><th>Black</th><th>Blue</th><th>Purple</th><th>Orange</th><th>Gold</th></tr>
<tr><th>Red Deck</th><td align="right">96%</td><td align="right">90%</td><td align="right">71%</td><td align="right">63%</td><td align="right">59%</td><td align="right">31%</td><td align="right">20%</td><td align="right">12%</td></tr>
<tr><th>Blue Deck</th><td align="right">99%</td><td align="right">96%</td><td align="right">85%</td><td align="right">77%</td><td align="right">74%</td><td align="right">51%</td><td align="right">37%</td><td align="right">24%</td></tr>
<tr><th>Yellow Deck</th><td align="right">97%</td><td align="right">96%</td><td align="right">81%</td><td align="right">78%</td><td align="right">73%</td><td align="right">49%</td><td align="right">37%</td><td align="right">21%</td></tr>
<tr><th>Green Deck</th><td align="right">96%</td><td align="right">94%</td><td align="right">81%</td><td align="right">79%</td><td align="right">63%</td><td align="right">38%</td><td align="right">24%</td><td align="right">13%</td></tr>
<tr><th>Black Deck</th><td align="right">83%</td><td align="right">67%</td><td align="right">43%</td><td align="right">41%</td><td align="right">31%</td><td align="right">13%</td><td align="right">8%</td><td align="right">3%</td></tr>
<tr><th>Magic Deck</th><td align="right">95%</td><td align="right">90%</td><td align="right">74%</td><td align="right">69%</td><td align="right">59%</td><td align="right">36%</td><td align="right">23%</td><td align="right">15%</td></tr>
<tr><th>Nebula Deck</th><td align="right">93%</td><td align="right">88%</td><td align="right">69%</td><td align="right">57%</td><td align="right">50%</td><td align="right">29%</td><td align="right">16%</td><td align="right">10%</td></tr>
<tr><th>Ghost Deck</th><td align="right">93%</td><td align="right">91%</td><td align="right">69%</td><td align="right">63%</td><td align="right">56%</td><td align="right">35%</td><td align="right">21%</td><td align="right">12%</td></tr>
<tr><th>Abandoned Deck</th><td align="right">94%</td><td align="right">86%</td><td align="right">66%</td><td align="right">61%</td><td align="right">52%</td><td align="right">28%</td><td align="right">16%</td><td align="right">11%</td></tr>
<tr><th>Checkered Deck</th><td align="right">96%</td><td align="right">90%</td><td align="right">71%</td><td align="right">61%</td><td align="right">58%</td><td align="right">30%</td><td align="right">21%</td><td align="right">12%</td></tr>
<tr><th>Zodiac Deck</th><td align="right">98%</td><td align="right">92%</td><td align="right">78%</td><td align="right">74%</td><td align="right">64%</td><td align="right">42%</td><td align="right">29%</td><td align="right">17%</td></tr>
<tr><th>Painted Deck</th><td align="right">92%</td><td align="right">87%</td><td align="right">58%</td><td align="right">53%</td><td align="right">46%</td><td align="right">19%</td><td align="right">16%</td><td align="right">5%</td></tr>
<tr><th>Anaglyph Deck</th><td align="right">94%</td><td align="right">85%</td><td align="right">62%</td><td align="right">58%</td><td align="right">49%</td><td align="right">25%</td><td align="right">16%</td><td align="right">8%</td></tr>
<tr><th>Plasma Deck</th><td align="right">91%</td><td align="right">87%</td><td align="right">64%</td><td align="right">52%</td><td align="right">46%</td><td align="right">23%</td><td align="right">12%</td><td align="right">6%</td></tr>
<tr><th>Erratic Deck</th><td align="right">95%</td><td align="right">88%</td><td align="right">67%</td><td align="right">58%</td><td align="right">52%</td><td align="right">29%</td><td align="right">17%</td><td align="right">10%</td></tr>
<tr><th>All decks</th><td align="right">94%</td><td align="right">88%</td><td align="right">69%</td><td align="right">63%</td><td align="right">55%</td><td align="right">32%</td><td align="right">21%</td><td align="right">12%</td></tr>
</table>

## How it works

- **Simulator:** A bit-exact Rust reimplementation of Balatro v1.0.1o, verified in lockstep against the real game and exposed to Python as a vectorized environment (`antezero_sim.VecEnv`).
- **Model:** An entity transformer over variable-length game-state tokens, with card effects (jokers, tarots, planets) encoded directly as token features and factored action heads.
- **Training:** PPO over parallel Rust environments with a decoupled critic and a stake curriculum spanning all 15 decks and 8 stakes.
- **Search:** Optional test-time determinized lookahead and within-round search (both disabled in the win-rate table above).
- **Real-game bridge:** A Steamodded mod and local bridge that rebuild the simulator state from the live game at every decision.

## More

- [sim/README.md](sim/README.md): the simulator and how it is checked against the real game
- [agent/README.md](agent/README.md): the agent's design, training and evaluation
- [bridge/README.md](bridge/README.md): the mod (`mod/`) and the real-game tools

## License

[MIT](LICENSE): use and modify it freely, keeping the copyright notice that
credits this repository.
