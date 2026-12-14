"""D193's third count: the time an engine took against the session's length.

    python3 times.py now                                   the clock, for a start
    python3 times.py one <begun> <engine> <condition> <draw> <length>   one line of times.tsv
    python3 times.py median <times.tsv> <engine> <condition>            lowest – median – highest
"""

import statistics
import sys
import time


def main(argv: list[str]) -> int:
    if argv[1] == "now":
        print(time.time())
    elif argv[1] == "one":
        begun, engine, condition, draw, length = argv[2:7]
        took = time.time() - float(begun)
        print(f"{engine}\t{condition}\t{draw}\t{took:.1f}\t{float(length):.1f}\t{took / float(length):.3f}")
    else:
        path, engine, condition = argv[2:5]
        shares = sorted(
            float(row[5])
            for row in (line.split("\t") for line in open(path, encoding="utf-8").read().splitlines())
            if row[0] == engine and row[1] == condition
        )
        print(f"time against the length: {shares[0]} – {statistics.median(shares):.3f} – {shares[-1]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
