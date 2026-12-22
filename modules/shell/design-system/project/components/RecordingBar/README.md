# RecordingBar

The recording bar is Kitokey's small window: one row on the surface, its options under it once opened,
the panel « Vérifier le son » in place of both, and its lines (a toast, the last meeting) growing it. Its rules are
`ui/window.css`'s own, under `#small`; its row and its controls are drawn by them, its buttons by the components.

## States

- **Idle**: the handle's mark in `--accent`, the record button's ring and dot in `--red`, the context's field on `--surface` edged by `--edge`, its placeholder naming it.
- **Recording**: the handle's dot in `--red`, the time in `--color-text`, each side's meter in `--accent` (you) or `--color-voice-others` (the others), the stop button on `--color-sunken`, the lock pressed in `--ok`.
- **Paused**: none. A recording stops; it never pauses, so the bar draws no such state.
- **Check panel open**: the panel on `--surface` in place of the row, each side's meter in `--accent` or `--color-voice-others`, its two buttons at the small size, the test sound secondary on `--color-surface`, the recording's start primary in `--color-accent`.
- **Error**: the last meeting's failure said in two lines in `--color-text`, the rest in its tooltip, « Ouvrir » beside it in `--accent`.
