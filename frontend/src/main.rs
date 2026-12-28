use contribution_core::DAYS_PER_WEEK;
use leptos::prelude::*;
use pixel_core::Level;

#[component]
fn App() -> impl IntoView {
    view! {
        <header class="topbar">
            <span class="brand">"GitHub Pixel Studio"</span>
            <span class="caption">"Make Your GitHub Contributions Art."</span>
        </header>
        <main>
            <section class="studio">
                <div class="eyebrow">"CONTRIBUTION CANVAS"</div>
                <h1>"Your year in pixels."</h1>
                <div class="grid" style=format!("--rows: {DAYS_PER_WEEK}") aria-label="Empty sample contribution canvas">
                    {(0..52 * DAYS_PER_WEEK).map(|_| view! { <span class="cell"></span> }).collect_view()}
                </div>
                <div class="legend"><span>"Less"</span>
                    {Level::ALL.into_iter().map(|level| view! { <span class=format!("swatch level-{}", level as u8)></span> }).collect_view()}
                    <span>"More"</span>
                </div>
            </section>
        </main>
        <footer>"Phase 1 · Editor foundation"</footer>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}

