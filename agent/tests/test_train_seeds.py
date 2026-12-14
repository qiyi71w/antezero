"""The training seed sample: the seeds the games of a run's training envs play, all of them training seeds (bucket
split v1: the first byte of SHA-256 of the seed is 0x10 or more)."""

import hashlib
import json

from antezero_agent import train_seeds
from antezero_agent.env import BalatroEnv, seed_start


def test_the_sample_lists_the_training_seeds_the_indexed_games_play(tmp_path):
    out = tmp_path / "seeds.json"
    train_seeds.main([str(out), "--seed", "2", "--count", "300"])
    doc = json.loads(out.read_text())
    assert (doc["version"], doc["config_seed"], doc["first_index"], doc["count"]) == (
        "train-seeds-v1", 2, 2_000_000_000, 300)
    assert len(doc["seeds"]) == 300
    env = BalatroEnv(record=True)
    for k, seed in enumerate(doc["seeds"]):
        env.reset(seed=seed_start(2) + k)
        assert env.script().split("\n", 1)[0].split()[1] == seed, k
        assert hashlib.sha256(seed.encode()).digest()[0] >= 0x10, seed
