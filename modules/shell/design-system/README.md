# design-system/

Kitokey's design system as `scripts/design-export.py` writes it from `ui/tokens.css` and `ui/components.css`, at commit `f119ca6e86f8573e60b7056c1c45626b66a9806c`. `tokens.css`: the code's own. `tokens.json`: the W3C Design Tokens format. `project/`: what Claude Design reads as it is. Never edited by hand.

## The screens' raw values

`ui/window.css` still writes values outside `tokens.css`; `tests/look-outside-tokens.txt` counts them, a ratchet that only goes down, and `cargo test --test look only_the_tokens_hold_a_value -- --nocapture` in modules/shell lists each one. These surfaces are migrated: they write none, and `tests/look.rs` fails on one.

- the command palette (`.palette`)
- the first run's steps (`.first-`)
- the versions dialog (`.versions-`)
- the share menu (`#share-`)
- the voices' panel (`.voice-`)
- the meeting page (`#meeting,.meeting-`)
- the recording bar (`#small,.small-,.check-,.mark,.handle,.trace,.next-context,.disclose-advanced`)
