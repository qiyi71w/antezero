"""The seeds of the first seed indices of a run's training envs, written as a versioned sample:

    python -m antezero_agent.train_seeds out.json [--seed 0] [--count 100000]

The training envs (make_vec_env) count seed indices from seed_start(cfg.seed) on, num_envs per step, and a game an
env starts plays the seed antezero_sim.balatro_seed_from_index derives from its index. The sample lists the seeds of
the first `count` indices in index order, not just the ones a run gets to play: {"version", "config_seed",
"first_index", "count", "seeds"}.
"""
import argparse
import json
from pathlib import Path

import antezero_sim

from .env import seed_start

VERSION = "train-seeds-v1"


def sample(seed, count):
    """The training seeds of the first `count` seed indices of a run with seed `seed`."""
    first = seed_start(seed)
    return [antezero_sim.balatro_seed_from_index(first + k) for k in range(count)]


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("out", type=Path)
    p.add_argument("--seed", type=int, default=0, help="the run's seed (cfg.seed)")
    p.add_argument("--count", type=int, default=100_000)
    a = p.parse_args(argv)
    doc = {"version": VERSION, "config_seed": a.seed, "first_index": seed_start(a.seed), "count": a.count,
           "seeds": sample(a.seed, a.count)}
    a.out.write_text(json.dumps(doc, indent=1) + "\n")


if __name__ == "__main__":
    main()
