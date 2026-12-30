//! A guide follows real actions. Navigating a step never approves or publishes anything.
use super::*;

const TITLES: [&str; 5] = [
    "Sign in with GitHub",
    "Fetch contributions",
    "Commit plan by date",
    "Generate verified history",
    "Publish to GitHub",
];
const HINTS: [&str; 5] = [
    "Start sign-in, then enter the code shown here at github.com/login/device. Check Pixel Studio for GitHub before approving.",
    "Choose a year and draw in the editor. Fetch your calendar to compare the drawing with your GitHub activity. This only reads data.",
    "Compare the three grids. Fill gaps adds only what is missing. Additive adds every painted pixel. Check the dates and totals below.",
    "Use an email linked to GitHub. Review the time zone and confirm the plan. Generation stays on this device.",
    "Choose a new or empty repository you own. Check visibility and the main branch, then confirm the push. For a retry, select the existing repository.",
];
const ANCHORS: [&str; 5] = [
    "studio-login",
    "studio-fetch",
    "commit-plan-table",
    "repository-export",
    "studio-publish",
];

fn jump(index: usize) {
    if let Some(element) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|doc| doc.get_element_by_id(ANCHORS[index]))
    {
        element.scroll_into_view();
    }
}

#[component]
pub(super) fn Tutorial(state: Integration, calendar: Memo<Calendar>) -> impl IntoView {
    let lang = state.language;
    let signed = move || state.environment.with(Environment::can_fetch);
    let active = Memo::new(move |_| {
        if !signed() {
            0usize
        } else if current_snapshot(state, &calendar.get()).is_none() {
            1
        } else if state.prepared.get() {
            4
        } else if state.reviewed.get() {
            3
        } else {
            2
        }
    });
    let browse = RwSignal::new(None::<usize>);
    let step = move || browse.get().unwrap_or_else(|| active.get());
    Effect::new(move |_| {
        active.track();
        state.guide_open.track();
        browse.set(None);
    });
    view! {
        <section class="studio-tour" aria-label=move||tr(lang.get(),"Getting started") data-step=move||step()+1>
            <div class="tour-nav">
                <strong>{move||format!("{}  ·  {}/5",tr(lang.get(),"Getting started"),step()+1)}</strong>
                <div class="tour-track">
                    {(0..5).map(|i|view!{
                        <button class:current=move||step()==i class:done=move||active.get().gt(&i)
                            aria-label=move||tr(lang.get(),TITLES[i]) aria-pressed=move||(step()==i).to_string()
                            on:click=move|_|browse.set(Some(i))>{i+1}</button>
                    }).collect_view()}
                </div>
                <button class="tour-dismiss" on:click=move|_|state.toggle_guide()><T text="Skip guide"/></button>
            </div>
            <div class="tour-content">
                <div aria-live="polite"><strong>{move||tr(lang.get(),TITLES[step()])}</strong>
                    <p>{move||tr(lang.get(),HINTS[step()])}</p>
                    <Show when=move||step()==0 && !state.login_code.get().is_empty()>
                        <code>{move||state.login_code.get()}</code>
                    </Show>
                </div>
                <button class="button secondary tour-action" on:click=move|_|{
                    let i=step();
                    if i>active.get() {browse.set(None);return;}
                    if i==2 {state.reviewed.set(true);browse.set(None);}
                    jump(i);
                }>{move||tr(lang.get(),if step()>active.get(){"Back to current step"}else{"Show me where"})}</button>
            </div>
        </section>
    }
}
