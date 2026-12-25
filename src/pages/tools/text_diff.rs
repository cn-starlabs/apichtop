use crate::components::{copy::CopyButton, layout::Layout};
use leptos::prelude::*;
use similar::{ChangeTag, TextDiff as Diff};

#[derive(PartialEq)]
struct Comparison {
    lines: Vec<(ChangeTag, String)>,
    added: usize,
    removed: usize,
}

fn compare(old: &str, new: &str) -> Result<Comparison, &'static str> {
    if [old, new]
        .iter()
        .any(|text| text.len() > 250_000 || text.lines().count() > 2000)
    {
        return Err("Use up to 2,000 lines and 250 KB per side.");
    }
    let mut result = Comparison {
        lines: vec![],
        added: 0,
        removed: 0,
    };
    for change in Diff::from_lines(old, new).iter_all_changes() {
        let prefix = match change.tag() {
            ChangeTag::Insert => {
                result.added += 1;
                "+ "
            }
            ChangeTag::Delete => {
                result.removed += 1;
                "- "
            }
            ChangeTag::Equal => "  ",
        };
        let ending = if change.missing_newline() {
            " ⏎ missing"
        } else {
            ""
        };
        result.lines.push((
            change.tag(),
            format!(
                "{prefix}{}{ending}",
                change.value().trim_end_matches(['\r', '\n'])
            ),
        ));
    }
    Ok(result)
}

#[component]
pub fn TextDiff() -> impl IntoView {
    let original = RwSignal::new("name: Apich\nversion: 1\n".to_string());
    let revised = RwSignal::new("name: Apich\nversion: 2\nactive: true\n".to_string());
    let result = Memo::new(move |_| compare(&original.read(), &revised.read()));
    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Text Diff"</h1>
                    <p>"Compare text line by line. Additions appear in green and removals in red."</p>
                </div>
                <div class="grid md:grid-cols-2 gap-5 mb-5">
                    {[(original,"original","Original"),(revised,"revised","Revised")].into_iter().map(|(input,id,title)| view!{
                        <div>
                            <label class="tool-label" for=id>{title}</label>
                            <textarea class="tool-textarea h-48" id=id spellcheck="false" prop:value=input
                                on:input=move |ev| input.set(event_target_value(&ev))></textarea>
                        </div>
                    }).collect_view()}
                </div>
                <div class="tool-panel">
                    {move || match result.read().as_ref() {
                        Err(err) => view! { <p role="alert">{*err}</p> }.into_any(),
                        Ok(diff) if diff.added + diff.removed == 0 => view! { <p role="status">"No differences"</p> }.into_any(),
                        Ok(diff) => {
                            let text = diff.lines.iter().map(|(_, line)| line.as_str()).collect::<Vec<_>>().join("\n");
                            view! {
                                <div class="flex items-center justify-between mb-4">
                                    <h2 role="status">{format!("{} added, {} removed",diff.added,diff.removed)}</h2>
                                    <CopyButton text=Signal::stored(text)/>
                                </div>
                                <pre class="overflow-auto max-h-96">{diff.lines.iter().map(|(tag,line)| view! {
                                    <span class=match tag {
                                        ChangeTag::Insert => "block bg-green-500/15 text-green-400",
                                        ChangeTag::Delete => "block bg-red-500/15 text-red-400",
                                        _ => "block",
                                    }>{line.clone()}</span>
                                }).collect_view()}</pre>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </Layout>
    }
}

#[test]
fn diff_counts_changes_and_bounds_work() {
    let diff = compare("a\nb\n", "a\nc\nd\n").unwrap();
    assert_eq!((diff.added, diff.removed), (2, 1));
    assert_eq!(compare("a", "a").unwrap().added, 0);
    assert!(compare("", &"a\n".repeat(2001)).is_err());
}
