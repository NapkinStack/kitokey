"""The days the store captures' meetings were held on (#2011): working days, whatever the day of the run."""
from __future__ import annotations
import datetime as dt


def store_days(run: dt.date, count: int) -> list[dt.date]:
    """`count` days before `run`, oldest first, two days apart; one that falls on a week-end, 25 December or 1 January is the
    working day before it."""
    days, day = [], run
    for _ in range(count):
        day -= dt.timedelta(days=2)
        while day.weekday() >= 5 or (day.month, day.day) in ((12, 25), (1, 1)):
            day -= dt.timedelta(days=1)
        days.insert(0, day)
    return days
