//! D67: a handler of the page that says nothing of a failure is named here, with why. `window.js` is
//! read by a JavaScript parser: a reading of its text was shown blind twice (#594, #595).

mod page;

use std::collections::BTreeMap;

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

/// The handlers that stay silent: what they answer — a command, or the first thing their `try` or
/// promise calls —, how many times, and why.
const SILENT: &[(&str, usize, &str)] = &[
    ("page_failed", 1, "the log itself: nowhere left to say it"),
    (
        "reports_offered",
        1,
        "the banner that offers to send an error's report (D265): not given, nothing is offered, and Settings keep the report",
    ),
    (
        "peaks_of",
        1,
        "the waveform not read: who spoke stays drawn from the transcript, as when no track reads (#1201)",
    ),
    (
        "sending_of",
        1,
        "what a summary offers to send (D110): not read, no send is offered and nothing is listed, and the next drawing reads again; it fails only when the meeting is gone",
    ),
    (
        "models_offered",
        1,
        "Settings' engine cards (D122, D223): not read, both cards are still drawn, without the size of the minutes' model nor the recommended model's mark; the next drawing reads again",
    ),
    (
        "transcription_model_gone",
        1,
        "whether a service still offers the model chosen (D251): not known, nothing is claimed of it, and it is asked again after an hour",
    ),
    ("makings", 2, "returns no `Result`: it cannot fail"),
    (
        "formats_offered",
        2,
        "returns no `Result`: it cannot fail — Refaire's list and the summary's format named (D130)",
    ),
    (
        "searched",
        2,
        "returns no `Result`: it cannot fail (D127); were it not answered, the rows filtered by their title stay, the search as it was before D127; in the palette (D128), the meetings named so stay alone",
    ),
    (
        "search_warmed",
        2,
        "returns no `Result`: it cannot fail (D127 b; asked at the first list drawn and on the search's focus, D127 c2); unanswered, the first search reads the files itself, only slower",
    ),
    (
        "dates_file_chosen",
        1,
        "returns an `Option`, `None` when the user closes the dialog: nothing chosen, nothing to say (D115)",
    ),
    (
        "export_file_chosen",
        1,
        "returns an `Option`, `None` when the user closes the dialog: nothing chosen, nothing to say (D121)",
    ),
    (
        "dates_resolved",
        2,
        "returns an `Option`, never an error: « Dates mentionnées » not offered, or its list left as it was, is what no answer means (D115)",
    ),
    ("header", 2, "returns no `Result`: it cannot fail"),
    ("meeting_seen", 1, "returns no `Result`: it cannot fail"),
    (
        "bar_fit",
        1,
        "returns no `Result`: it cannot fail; a size refused leaves the bar as it was",
    ),
    (
        "microphones_listed",
        1,
        "it returns a failed reading as `unread`, which the list says; the command itself cannot fail, and a later opening reads again",
    ),
    (
        "recording_now",
        2,
        "returns no `Result`: it cannot fail — read by the bar and by the page of the meeting being recorded (#1076)",
    ),
    (
        "next_context",
        1,
        "returns no `Result`: it cannot fail; the bar's field at rest is then shown empty (D91)",
    ),
    (
        "sound_check_open",
        1,
        "returns no `Result`: false, nothing opened — the panel says it; it cannot fail otherwise",
    ),
    ("sound_check_now", 2, "returns no `Result`: it cannot fail"),
    (
        "sound_check_mark",
        1,
        "returns no `Result`: a refusal is `marked: false`, and then nothing plays — the call's sentence says why",
    ),
    (
        "sound_check_close",
        2,
        "returns no `Result`: it cannot fail, and ends what it can — the panel's close, and a close of what opened after the panel closed",
    ),
    (
        "models_resume",
        1,
        "returns no `Result`: how the fetches go is said where it is shown",
    ),
    (
        "fetch",
        1,
        "what D222's download control and a failed fetch's « Try again » call, `model_fetch`, `llm_fetch`, `model_offered_fetch` or `voices_fetch`, returns no `Result`: how the fetch goes, and why it failed, are said where it is shown (D143, D222, #1795)",
    ),
    (
        "model_cancel",
        1,
        "returns no `Result`: it cannot fail, and the fetch it stops says its end where it was shown (D222)",
    ),
    (
        "stop",
        1,
        "what the download control's « Cancel » calls, `model_cancel` or `voices_cancel`, returns no `Result`: it cannot fail, and the fetch it stops says its end where it was shown (D222, #1795)",
    ),
    (
        "registry_refresh",
        1,
        "`.catch(() => null)`: a refusal is said once by the lines after it, the list held kept (D221)",
    ),
    (
        "speech_installed",
        1,
        "`.then(() => true, () => false)`: the answer is said by the lines after it; the assistant's logs it",
    ),
    (
        "speech_shown",
        1,
        "an offer: returns `Ok` on what it reads, and is simply absent otherwise",
    ),
    (
        "text_scale",
        1,
        "returns no `Result`: GNOME's text scale unread is 1, the page as drawn, and the shell logs why (D175)",
    ),
    (
        "settings_saved",
        2,
        "the zoom left by Ctrl + or Ctrl − (D175), the speed a meeting is played at (D257): not kept, each still holds until Kitokey quits, and the next change saves it again",
    ),
    ("URL", 5, "no command: an address that does not parse is kept as it was typed"),
    ("audio.play", 1, "no command: its handler is the player's own"),
];

/// The command asked for in what it visits, the last one.
#[derive(Default)]
struct Asked(Option<String>);

impl<'a> Visit<'a> for Asked {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        walk::walk_call_expression(self, call);
        let invoked = match &call.callee {
            Expression::Identifier(name) => name.name == "invoke",
            Expression::StaticMemberExpression(member) => member.property.name == "invoke",
            _ => false,
        };
        if invoked && let Some(Argument::StringLiteral(name)) = call.arguments.first() {
            self.0 = name.value.as_str().map(str::to_string);
        }
    }
}

/// The first thing it visits calls: what a handler answers when no command is there to name it.
struct FirstCall<'s> {
    source: &'s str,
    found: Option<String>,
}

impl<'a> Visit<'a> for FirstCall<'_> {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        walk::walk_call_expression(self, call);
        if self.found.is_none() {
            self.found = Some(call.callee.span().source_text(self.source).to_string());
        }
    }

    fn visit_new_expression(&mut self, new: &NewExpression<'a>) {
        if self.found.is_none() {
            self.found = Some(new.callee.span().source_text(self.source).to_string());
        }
    }
}

/// Whether a handler uses a sentence: the page's words or what it caught, given to a call or
/// assigned — never only held in a declaration, a test or a value thrown away — or logs it.
#[derive(Default)]
struct Says {
    caught: Option<String>,
    using: bool,
    held: bool,
    says: bool,
}

impl Says {
    fn using<F: FnOnce(&mut Self)>(&mut self, visit: F) {
        let was = self.using;
        self.using = !self.held;
        visit(self);
        self.using = was;
    }
}

impl<'a> Visit<'a> for Says {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if let Expression::Identifier(name) = &call.callee
            && name.name == "pageFailed"
        {
            self.says = true;
        }
        self.visit_expression(&call.callee);
        self.using(|says| {
            for argument in &call.arguments {
                says.visit_argument(argument);
            }
        });
    }

    fn visit_assignment_expression(&mut self, assignment: &AssignmentExpression<'a>) {
        self.using(|says| says.visit_expression(&assignment.right));
    }

    fn visit_variable_declarator(&mut self, declarator: &VariableDeclarator<'a>) {
        let was = self.held;
        self.held = true;
        walk::walk_variable_declarator(self, declarator);
        self.held = was;
    }

    fn visit_identifier_reference(&mut self, name: &IdentifierReference<'a>) {
        if self.using && (name.name == "words" || self.caught.as_deref() == Some(name.name.as_str())) {
            self.says = true;
        }
    }
}

/// Every handler of `page`.
struct Reading<'s> {
    source: &'s str,
    silent: BTreeMap<String, usize>,
}

impl Reading<'_> {
    fn found(&mut self, name: String) {
        *self.silent.entry(name).or_insert(0) += 1;
    }

    /// The answer of `receiver`, by the command in it, or else what it is.
    fn promise<'a>(&mut self, receiver: &Expression<'a>, handler: &Argument<'a>) {
        let mut asked = Asked::default();
        asked.visit_expression(receiver);
        let name = asked.0.unwrap_or_else(|| {
            let text = receiver.span().source_text(self.source);
            text.split('(').next().unwrap_or(text).to_string()
        });
        let says = match handler {
            Argument::ArrowFunctionExpression(arrow) => {
                let mut says = Says {
                    caught: first_parameter(&arrow.params),
                    ..Default::default()
                };
                says.visit_arrow_function_expression(arrow);
                says.says
            }
            Argument::FunctionExpression(function) => {
                let mut says = Says {
                    caught: first_parameter(&function.params),
                    ..Default::default()
                };
                if let Some(body) = &function.body {
                    says.visit_function_body(body);
                }
                says.says
            }
            Argument::Identifier(name) => name.name == "pageFailed",
            _ => false,
        };
        if !says {
            self.found(name);
        }
    }
}

fn first_parameter(params: &FormalParameters) -> Option<String> {
    params.items.first()?.pattern.get_identifier_name().map(|name| name.to_string())
}

impl<'a> Visit<'a> for Reading<'_> {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if let Expression::StaticMemberExpression(member) = &call.callee {
            let handler = match member.property.name.as_str() {
                "catch" => call.arguments.first(),
                "then" => call.arguments.get(1),
                _ => None,
            };
            if let Some(handler) = handler {
                self.promise(&member.object, handler);
            }
        }
        walk::walk_call_expression(self, call);
    }

    fn visit_try_statement(&mut self, statement: &TryStatement<'a>) {
        if let Some(handler) = &statement.handler {
            let caught = handler
                .param
                .as_ref()
                .and_then(|param| param.pattern.get_identifier_name())
                .map(|name| name.to_string());
            let mut says = Says {
                caught,
                ..Default::default()
            };
            says.visit_block_statement(&handler.body);
            if !says.says {
                let mut asked = Asked::default();
                asked.visit_block_statement(&statement.block);
                let name = asked.0.unwrap_or_else(|| {
                    let mut first = FirstCall {
                        source: self.source,
                        found: None,
                    };
                    first.visit_block_statement(&statement.block);
                    first.found.unwrap_or_default()
                });
                self.found(name);
            }
        }
        walk::walk_try_statement(self, statement);
    }
}

/// What the page handles without a word, and how many times.
fn silent(page: &str) -> BTreeMap<String, usize> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, page, SourceType::mjs()).parse();
    assert!(parsed.diagnostics.is_empty(), "the page does not parse: {:?}", parsed.diagnostics);
    let mut reading = Reading {
        source: page,
        silent: BTreeMap::new(),
    };
    reading.visit_program(&parsed.program);
    reading.silent
}

#[test]
fn a_command_that_fails_says_so_or_is_named_here_with_why() {
    let found = silent(&page::script());
    let named: BTreeMap<String, usize> = SILENT.iter().map(|(name, count, _)| (name.to_string(), *count)).collect();
    assert_eq!(found, named, "a failure that says nothing: say it, or name it in SILENT with why");
}

#[test]
fn the_reading_tells_what_says_from_what_does_not() {
    let page = r#"
        await invoke("quiet", { x }).catch(() => []);
        await invoke("told").catch((why) => { said.textContent = fill(words.no, why); });
        try { await invoke("hushed", { y: {} }); } catch { }
        try { await invoke("spoken"); } catch (why) { said.textContent = words.no; }
        try { new URL(text); } catch {}
        await invoke("ignored").catch((why) => {});
        await invoke("drawn").catch((why) => { said.textContent = why; });
        await invoke("logged").catch((why) => pageFailed(why));
        invoke("then1").then(ok, () => {});
        invoke("then2").then(null, () => []);
        invoke("thenSaid").then(ok, (why) => { said.textContent = why; });
        invoke("thenOnly").then(ok);
        invoke("function").catch(function () {});
        invoke("named").catch(noop);
        try { await invoke("tight"); }catch {}
        try { await invoke("newline"); }
        catch {}
        try { await invoke("voided"); } catch (why) { void why; }
        invoke("commented").catch(() => { /* why not */ });
        invoke("held").catch(() => { const q = words.none; });
        invoke("held2").catch(() => { let q = words.none; });
        try { await invoke("bare"); } catch (why) { why; }
        try { await invoke("tested"); } catch (why) { if (why) {} }
        invoke ("spaced") . catch (() => {});
        invoke("returned").catch((why) => why);
        invoke("thrown").catch(() => words.none);
        invoke("near").catch(() => { said.textContent = whyNot + keywords.x; });
        const p = invoke("kept");
        p.then(ok, () => {});
        p.catch(noop);
        ask("mine").catch(noop);
        try { await helper(); } catch {}
        const quoted = /'/; invoke("regex").catch(() => {});
    "#;
    let expected: BTreeMap<String, usize> = [
        ("URL", 1),
        ("ask", 1),
        ("bare", 1),
        ("commented", 1),
        ("function", 1),
        ("held", 1),
        ("held2", 1),
        ("helper", 1),
        ("hushed", 1),
        ("ignored", 1),
        ("named", 1),
        ("near", 1),
        ("newline", 1),
        ("p", 2),
        ("quiet", 1),
        ("regex", 1),
        ("returned", 1),
        ("spaced", 1),
        ("tested", 1),
        ("then1", 1),
        ("then2", 1),
        ("thrown", 1),
        ("tight", 1),
        ("voided", 1),
    ]
    .map(|(name, count)| (name.to_string(), count))
    .into();
    assert_eq!(silent(page), expected);
}
