use crate::{
    color,
    i18n::{Language, T, date_label, day_name, month_name, tr},
    studio::{Studio, download_json},
};
use contribution_core::{
    Calendar,
    github::{ApiError, ContributionSnapshot},
    planner::{
        CommitPlan, DEFAULT_DAILY_LIMIT, DEFAULT_TOTAL_LIMIT, MAX_DAILY_LIMIT, MAX_TOTAL_LIMIT,
        ModelKind, Outcome, PlanSettings, Thresholds, build_plan,
    },
};
use gloo_net::http::Request;
use leptos::{html, prelude::*};
use pixel_core::{Level, PixelArt, Point};

#[derive(Clone, Copy)]
pub struct Integration {
    pub open: RwSignal<bool>,
    snapshot: RwSignal<Option<ContributionSnapshot>>,
    loading: RwSignal<bool>,
    error: RwSignal<String>,
    request_id: RwSignal<u64>,
    model: RwSignal<ModelKind>,
    fixed: RwSignal<[u32; 4]>,
    total: RwSignal<u32>,
    daily: RwSignal<u32>,
    show_all: RwSignal<bool>,
    api_palette: RwSignal<bool>,
    export_status: RwSignal<String>,
    language: RwSignal<Language>,
}

impl Integration {
    pub fn new(language: RwSignal<Language>) -> Self {
        Self {
            open: RwSignal::new(false),
            snapshot: RwSignal::new(None),
            loading: RwSignal::new(false),
            error: RwSignal::new(String::new()),
            request_id: RwSignal::new(0),
            model: RwSignal::new(ModelKind::Observed),
            fixed: RwSignal::new(Thresholds::default().minimums()),
            total: RwSignal::new(DEFAULT_TOTAL_LIMIT),
            daily: RwSignal::new(DEFAULT_DAILY_LIMIT),
            show_all: RwSignal::new(false),
            api_palette: RwSignal::new(false),
            export_status: RwSignal::new(String::new()),
            language,
        }
    }

    pub fn fetch(self, calendar: Calendar) {
        let (Some(start), Some(end)) = (calendar.start(), calendar.end()) else {
            self.error.set(tr(
                self.language.get_untracked(),
                "Select a dated calendar in the editor first.",
            ));
            return;
        };
        let id = self
            .request_id
            .try_update(|id| {
                *id = id.wrapping_add(1);
                *id
            })
            .unwrap_or(0);
        self.loading.set(true);
        self.error.set(String::new());
        self.export_status.set(String::new());
        self.snapshot.set(None);
        leptos::task::spawn_local(async move {
            let url = format!("/api/github/calendar?start={start}&end={end}&refresh=true");
            let result=match Request::get(&url).send().await {
                Ok(response) if response.ok() => response.json::<ContributionSnapshot>().await.map_err(|_| tr(self.language.get_untracked(), "The local backend returned an invalid calendar. Start the API server and retry.")),
                Ok(response) => {
                    let error=response.json::<ApiError>().await.ok().map(|error|error.message)
                        .unwrap_or_else(||tr(self.language.get_untracked(), "The GitHub API backend is unavailable at this address. Start pixel-studio-backend with --use-gh and open its localhost URL."));
                    Err(error)
                }
                Err(_) => Err(tr(self.language.get_untracked(), "Could not reach the local GitHub API backend. Check that it is running.")),
            };
            if self.request_id.get_untracked() != id {
                return;
            }
            self.loading.set(false);
            match result {
                Ok(snapshot) if snapshot.data().start == start && snapshot.data().end == end => {
                    self.snapshot.set(Some(snapshot))
                }
                Ok(_) => self.error.set(tr(
                    self.language.get_untracked(),
                    "The backend returned a different calendar range.",
                )),
                Err(error) => self.error.set(tr(self.language.get_untracked(), &error)),
            }
        });
    }

    pub fn connected_login(self, calendar: &Calendar) -> Option<String> {
        current_snapshot(self, calendar).map(|snapshot| snapshot.data().profile.login.clone())
    }

    fn settings(self) -> Result<PlanSettings, String> {
        let model = self.model.get();
        let fixed_thresholds = if model == ModelKind::Fixed {
            Thresholds::try_from(self.fixed.get()).map_err(|error| error.to_string())?
        } else {
            Thresholds::default()
        };
        Ok(PlanSettings {
            model,
            fixed_thresholds,
            total_limit: self.total.get(),
            daily_limit: self.daily.get(),
        })
    }
}

fn current_snapshot(state: Integration, calendar: &Calendar) -> Option<ContributionSnapshot> {
    state.snapshot.get().filter(|snapshot| {
        calendar.start() == Some(snapshot.data().start)
            && calendar.end() == Some(snapshot.data().end)
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GraphKind {
    Actual,
    Target,
    Forecast,
}

impl GraphKind {
    fn id(self) -> &'static str {
        match self {
            Self::Actual => "actual-contribution-grid",
            Self::Target => "target-contribution-grid",
            Self::Forecast => "forecast-contribution-grid",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Actual => "Actual GitHub contributions",
            Self::Target => "Target design",
            Self::Forecast => "Estimated contribution graph",
        }
    }
}

struct GraphCell {
    date: Option<chrono::NaiveDate>,
    level: Option<Level>,
    count: Option<u32>,
    color: String,
    api_color: Option<String>,
    label: String,
}

struct GraphCellContext<'a> {
    calendar: &'a Calendar,
    target: &'a PixelArt,
    snapshot: Option<&'a ContributionSnapshot>,
    plan: Option<&'a CommitPlan>,
    api_palette: bool,
    language: Language,
}

fn cell(context: GraphCellContext<'_>, point: Point, kind: GraphKind) -> GraphCell {
    let GraphCellContext {
        calendar,
        target,
        snapshot,
        plan,
        api_palette,
        language,
    } = context;
    let date = calendar.date_at(point);
    if !calendar.valid(point) {
        return GraphCell {
            date: None,
            level: None,
            count: None,
            color: "transparent".into(),
            api_color: None,
            label: tr(language, "Outside calendar range"),
        };
    }
    let base_label = date
        .map(|date| date_label(language, date))
        .unwrap_or_else(|| tr(language, "Simulation cell"));
    let (level, count, fill, label) = match kind {
        GraphKind::Target => {
            let level = target.get(point).unwrap_or_default();
            (
                Some(level),
                None,
                color(level).to_owned(),
                format!(
                    "{} · {} {}",
                    base_label,
                    tr(language, "target level"),
                    level as u8
                ),
            )
        }
        GraphKind::Actual => {
            if let Some(day) = date.and_then(|date| snapshot?.day(date)) {
                (
                    Some(day.level),
                    Some(day.count),
                    if api_palette {
                        day.color.clone()
                    } else {
                        color(day.level).to_owned()
                    },
                    format!(
                        "{base_label} · {} {} · {} {} · API {}",
                        day.count,
                        tr(language, "contributions"),
                        tr(language, "level"),
                        day.level as u8,
                        day.color
                    ),
                )
            } else {
                let reason = if date
                    .zip(snapshot)
                    .is_some_and(|(date, snapshot)| date > snapshot.data().queried_through)
                {
                    tr(language, "Not queried")
                } else {
                    tr(language, "No observation")
                };
                (
                    None,
                    None,
                    "transparent".into(),
                    format!("{base_label} · {reason}"),
                )
            }
        }
        GraphKind::Forecast => {
            if let Some(row) = date.and_then(|date| {
                let start = calendar.start()?;
                let offset = date.signed_duration_since(start).num_days() as usize;
                plan?.days.get(offset).filter(|row| row.date == date)
            }) {
                let label = match (row.projected_count, row.projected_level) {
                    (Some(count), Some(level)) => format!(
                        "{base_label} · {} {} · {} {} · +{} {}",
                        tr(language, "estimated"),
                        count,
                        tr(language, "level"),
                        level as u8,
                        row.add,
                        tr(language, "commits")
                    ),
                    _ => format!(
                        "{base_label} · {}",
                        tr(language, outcome_label(row.outcome))
                    ),
                };
                (
                    row.projected_level,
                    row.projected_count,
                    row.projected_level
                        .map(color)
                        .unwrap_or("transparent")
                        .to_owned(),
                    label,
                )
            } else {
                (
                    None,
                    None,
                    "transparent".into(),
                    format!("{base_label} · {}", tr(language, "No estimate")),
                )
            }
        }
    };
    GraphCell {
        date,
        level,
        count,
        color: fill,
        api_color: if kind == GraphKind::Actual {
            date.and_then(|date| snapshot?.day(date))
                .map(|day| day.color.clone())
        } else {
            None
        },
        label,
    }
}

#[component]
fn CalendarGraph(
    kind: GraphKind,
    calendar: Calendar,
    target: PixelArt,
    snapshot: Option<ContributionSnapshot>,
    plan: Option<CommitPlan>,
    #[prop(optional)] api_palette: bool,
) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    let width = calendar.width();
    let step = 12;
    let left = 30;
    let top = 20;
    let months = calendar.month_labels();
    view! {
        <svg id=kind.id() class="integration-grid" role="img" aria-label=move || tr(language.get(), kind.label())
            viewBox=format!("0 0 {} 108",left+width*step+3)>
            {months.into_iter().map(|(x,name)|view!{<text class="preview-label" x={left+x*step} y="13">{month_name(language.get(), name)}</text>}).collect_view()}
            {[1usize,3,5].into_iter().map(|y|view!{<text class="preview-label" x="2" y={top+y*step+8}>{move || day_name(language.get(), y)}</text>}).collect_view()}
            {move || (0..width*7).map(|index| {
        let point=Point{x:index%width,y:index/width};
        let cell=cell(GraphCellContext { calendar: &calendar, target: &target, snapshot: snapshot.as_ref(), plan: plan.as_ref(), api_palette, language: language.get() },point,kind);
        let valid=calendar.valid(point);
        let class=if cell.level.is_none() {"integration-cell missing"}else{"integration-cell"};
        view! {
            <rect x={left+point.x*step} y={top+point.y*step} width="10" height="10" rx="2" class=class fill=cell.color
                data-date=cell.date.map(|date|date.to_string()).unwrap_or_default()
                data-level=cell.level.map(|level|(level as u8).to_string()).unwrap_or_default()
                data-count=cell.count.map(|count|count.to_string()).unwrap_or_default()
                data-api-color=cell.api_color.unwrap_or_default()
                data-valid=valid.to_string()>
                <title>{cell.label}</title>
            </rect>
        }
            }).collect_view()}
        </svg>
    }
}

fn outcome_label(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Matches => "Matches",
        Outcome::Planned => "Add commits",
        Outcome::ExistingAbove => "Existing above target",
        Outcome::PredictionBelow => "Estimate below target",
        Outcome::Future => "Future date",
        Outcome::Missing => "Missing data",
    }
}

fn model_description(model: ModelKind) -> &'static str {
    match model {
        ModelKind::Fixed => "User-defined minimum contribution counts.",
        ModelKind::Observed => "Minimum counts consistent with the observed count and level pairs.",
        ModelKind::Relative => {
            "Observed thresholds rescaled to the projected peak, with bounded recalculation."
        }
    }
}

#[component]
fn PlanControls(
    state: Integration,
    plan: Memo<Result<Option<CommitPlan>, String>>,
) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    view! {
        <section class="integration-section">
            <h3><T text="Planning model"/></h3>
            <label class="generator-field"><T text="Count estimation"/>
                <select aria-label=move || tr(language.get(), "Contribution count model") prop:value=move||match state.model.get(){ModelKind::Fixed=>"fixed",ModelKind::Observed=>"observed",ModelKind::Relative=>"relative"}
                    on:change=move|event|state.model.set(match event_target_value(&event).as_str(){"fixed"=>ModelKind::Fixed,"relative"=>ModelKind::Relative,_=>ModelKind::Observed})>
                    <option value="observed"><T text="Observed levels"/></option><option value="relative"><T text="Relative estimate"/></option><option value="fixed"><T text="Fixed counts"/></option>
                </select>
            </label>
            <p class="generator-note">{move||tr(language.get(), model_description(state.model.get()))}</p>
            <Show when=move||state.model.get()==ModelKind::Fixed>
                <div class="threshold-fields">
                    {(0..4).map(|index|view!{
                        <label><i style:background=color(Level::ALL[index+1])></i><span>{format!("L{}",index+1)}</span>
                            <input type="number" min="1" max="4294967295" aria-label=format!("Threshold level {}",index+1) disabled={index==0}
                                prop:value=move||state.fixed.get()[index].to_string()
                                on:change=move|event|state.fixed.update(|values|values[index]=event_target_value(&event).parse().unwrap_or(0))/>
                        </label>
                    }).collect_view()}
                </div>
            </Show>
            {move||plan.get().ok().flatten().map(|value|view!{
                <div class="threshold-summary">
                    <span>{if value.settings.model==ModelKind::Fixed{tr(language.get(), "Fixed minimum counts")}else if value.calibration.fitted{tr(language.get(), "Fitted minimum counts")}else{tr(language.get(), "Default estimate · no positive observations")}}</span>
                    <div>{value.planned_thresholds.minimums().into_iter().enumerate().map(|(index,count)|view!{<span><i style:background=color(Level::ALL[index+1])></i><b>{count}</b></span>}).collect_view()}</div>
                    {if value.planned_thresholds!=value.predicted_thresholds {view!{<small>{format!("Projected scale: {:?}",value.predicted_thresholds.minimums())}</small>}.into_any()}else{().into_any()}}
                </div>
            })}
        </section>
        <section class="integration-section">
            <h3><T text="Commit budget"/></h3>
            <label class="generator-field"><T text="Maximum total"/>
                <input type="number" min="1" max=MAX_TOTAL_LIMIT aria-label=move || tr(language.get(), "Maximum total commits") prop:value=move||state.total.get().to_string()
                    on:change=move|event|state.total.set(event_target_value(&event).parse().unwrap_or(0))/>
            </label>
            <label class="generator-field"><T text="Maximum per day"/>
                <input type="number" min="1" max=MAX_DAILY_LIMIT aria-label=move || tr(language.get(), "Maximum daily commits") prop:value=move||state.daily.get().to_string()
                    on:change=move|event|state.daily.set(event_target_value(&event).parse().unwrap_or(0))/>
            </label>
            <p class="generator-note">{format!("{}: {MAX_TOTAL_LIMIT} · {MAX_DAILY_LIMIT}", tr(language.get(), "Hard limits (total / per date)"))}</p>
        </section>
    }
}

#[component]
fn AccountCard(state: Integration, calendar: Memo<Calendar>) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    view! {
        <section class="integration-section account-card">
            <h3><T text="GitHub account"/></h3>
            {move || if let Some(snapshot)=current_snapshot(state,&calendar.get()) {
                let data=snapshot.data();
                let initials=data.profile.login.chars().take(2).collect::<String>().to_uppercase();
                let login=format!("@{}",data.profile.login);
                let name=data.profile.name.clone().unwrap_or_else(||data.profile.login.clone());
                view!{
                    <div class="account-identity"><span class="account-avatar">{initials}</span><div><strong>{name}</strong><span>{login}</span></div></div>
                    <div class="account-details">
                        <span class="account-connected"><i></i><T text="Authenticated viewer"/></span>
                        <span>{format!("{} {} UTC",tr(language.get(), "Fetched"),data.fetched_at.format("%b %d, %H:%M"))}</span>
                        <span>{format!("{} {}",tr(language.get(), "Observed through"),date_label(language.get(), data.queried_through))}</span>
                        {data.rate_limit.as_ref().map(|rate|view!{<span>{format!("{} {}",rate.remaining,tr(language.get(), "API points remaining"))}</span>})}
                    </div>
                }.into_any()
            } else {
                view!{<div class="account-empty"><span class="account-avatar">"GH"</span><div><strong><T text="No snapshot"/></strong><span><T text="Use your local GitHub credential"/></span></div></div>}.into_any()
            }}
            <p class="generator-note"><T text="Read-only access to the signed-in account. Visibility depends on the authorized credential."/></p>
            <button class="button secondary integration-fetch" aria-label=move || tr(language.get(), "Fetch GitHub contributions")
                disabled=move||state.loading.get()||calendar.get().start().is_none()
                on:click=move |_|state.fetch(calendar.get_untracked())>
                {move||tr(language.get(), if state.loading.get(){"Fetching…"}else if current_snapshot(state,&calendar.get()).is_some(){"Refresh contributions"}else{"Fetch contributions"})}
            </button>
            <div class="integration-error" role="status">{move||state.error.get()}</div>
            <Show when=move||state.snapshot.with(|value|value.is_some()) && current_snapshot(state,&calendar.get()).is_none()>
                <div class="integration-error"><T text="Calendar changed. Fetch a new snapshot for this range."/></div>
            </Show>
        </section>
    }
}

fn summary_messages(plan: &CommitPlan, language: Language) -> Vec<String> {
    let summary = &plan.summary;
    let mut messages = Vec::new();
    if !plan.calibration.fitted && plan.settings.model != ModelKind::Fixed {
        messages.push(tr(
            language,
            "No positive level observations. The model uses default estimated counts.",
        ));
    }
    if summary.total_limit_exceeded {
        messages.push(format!(
            "{} {}.",
            tr(language, "Total exceeds the selected budget of"),
            plan.settings.total_limit
        ));
    }
    if summary.daily_limit_violations > 0 {
        messages.push(format!(
            "{} {} {} {}.",
            summary.daily_limit_violations,
            tr(language, "dates exceed the daily budget of"),
            plan.settings.daily_limit,
            tr(language, "commits per day")
        ));
    }
    if summary.future_targets > 0 {
        messages.push(format!(
            "{} {}",
            summary.future_targets,
            tr(language, "painted dates are after the snapshot date.")
        ));
    }
    if summary.missing_days > 0 {
        messages.push(format!(
            "{} {}",
            summary.missing_days,
            tr(language, "past dates have no observation.")
        ));
    }
    if summary.snapshot_total_mismatch {
        messages.push(tr(language, "Reported GitHub total differs from the observed daily total; refresh before generating."));
    }
    if !summary.model_converged {
        messages.push(tr(
            language,
            "Relative estimate did not converge within the iteration/budget limit.",
        ));
    }
    if summary.existing_above_target > 0 {
        messages.push(format!("{} {}", summary.existing_above_target, tr(language, "dates exceed their desired level under this model. Existing contributions cannot be removed by additions.")));
    }
    if summary.predicted_below_target > 0 {
        messages.push(format!(
            "{} {}",
            summary.predicted_below_target,
            tr(language, "dates are estimated below their target level.")
        ));
    }
    messages
}

#[component]
fn PlanTable(state: Integration, plan: Memo<Result<Option<CommitPlan>, String>>) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    view! {
        <section id="commit-plan-table" class="plan-table-section">
            <div class="plan-table-header"><h3><T text="Commit plan by date"/></h3>
                <label class="generator-check"><input type="checkbox" aria-label=move || tr(language.get(), "Show all dates") prop:checked=move||state.show_all.get()
                    on:change=move|event|state.show_all.set(event_target_checked(&event))/><T text="Show all dates"/></label>
            </div>
            {move||match plan.get(){
                Ok(Some(plan))=>{
                    let show_all=state.show_all.get();
                    let rows=plan.days.into_iter().filter(|row|show_all||row.add>0||matches!(row.outcome,Outcome::ExistingAbove|Outcome::PredictionBelow|Outcome::Missing)||(row.outcome==Outcome::Future&&row.target_level!=Level::Empty)).collect::<Vec<_>>();
                    if rows.is_empty(){return view!{<div class="plan-table-empty"><T text="No additions or conflicts for this design under the selected model."/></div>}.into_any()}
                    view!{
                        <div class="plan-table-scroll"><table class="plan-table">
                            <thead><tr><th><T text="Date"/></th><th><T text="Current"/></th><th><T text="Target"/></th><th><T text="Add"/></th><th><T text="Estimated"/></th><th><T text="Status"/></th></tr></thead>
                            <tbody>{rows.into_iter().map(|row|{
                                let current=row.baseline_count.map(|count|format!("{count} · L{}",row.observed_level.unwrap_or_default() as u8)).unwrap_or_else(||"—".into());
                                let projected=row.projected_count.map(|count|format!("{count} · L{}",row.projected_level.unwrap_or_default() as u8)).unwrap_or_else(||"—".into());
                                let status=if row.exceeds_daily_limit{"Over daily limit"}else{outcome_label(row.outcome)};
                                let warning=row.exceeds_daily_limit||matches!(row.outcome,Outcome::ExistingAbove|Outcome::PredictionBelow|Outcome::Missing|Outcome::Future);
                                view!{<tr data-plan-date=row.date.to_string() data-plan-add=row.add data-plan-outcome=format!("{:?}",row.outcome)>
                                    <td>{date_label(language.get(), row.date)}</td><td>{current}</td><td>{format!("L{} · {}",row.target_level as u8,row.target_count)}</td>
                                    <td class:positive-add=(row.add>0)>{if row.add>0{format!("+{}",row.add)}else{"0".into()}}</td>
                                    <td>{projected}</td><td><span class="plan-status" class:warning=warning>{tr(language.get(), status)}</span></td>
                                </tr>}
                            }).collect_view()}</tbody>
                        </table></div>
                    }.into_any()
                }
                _=>view!{<div class="plan-table-empty"><T text="Fetch a contribution snapshot to calculate the plan."/></div>}.into_any()
            }}
        </section>
    }
}

#[component]
pub fn GithubDialog(studio: Studio, state: Integration) -> impl IntoView {
    let dialog_ref = NodeRef::<html::Dialog>::new();
    let calendar = Memo::new(move |_| studio.session.with(|session| session.project.calendar()));
    let target = Memo::new(move |_| {
        studio
            .session
            .with(|session| session.project.layers.composite())
    });
    Effect::new(move |_| {
        let open = state.open.get();
        if let Some(dialog) = dialog_ref.get() {
            if open && !dialog.open() {
                studio.cancel_gesture();
                if dialog.show_modal().is_err() {
                    state.open.set(false);
                }
            } else if !open && dialog.open() {
                dialog.close();
            }
        }
    });
    let plan = Memo::new(move |_| {
        let calendar = calendar.get();
        let Some(snapshot) = current_snapshot(state, &calendar) else {
            return Ok(None);
        };
        let settings = state.settings()?;
        build_plan(&calendar, &target.get(), &snapshot, settings)
            .map(Some)
            .map_err(|error| error.to_string())
    });
    view! {
        <dialog node_ref=dialog_ref id="github-dialog" class="generator-dialog github-dialog" aria-labelledby="github-title"
            on:cancel=move|event:web_sys::Event|{event.prevent_default();state.open.set(false);}
            on:close=move|_:web_sys::Event|{if dialog_ref.get_untracked().is_some_and(|dialog|!dialog.open()){state.open.set(false);}}>
            <header class="generator-dialog-header">
                <div><h2 id="github-title"><T text="GitHub contributions & plan"/></h2><span>{move||{
                    let cal=calendar.get();
                    match(cal.start(),cal.end()){(Some(start),Some(end))=>format!("{} – {}",date_label(state.language.get(),start),date_label(state.language.get(),end)),_=>tr(state.language.get(),"Simulation · select a dated calendar")}
                }}</span></div>
                <div class="github-header-actions"><span class="live-indicator"><i></i><T text="Read-only"/></span><button class="icon-button" aria-label="Close GitHub panel" on:click=move|_|state.open.set(false)>"×"</button></div>
            </header>
            <div class="integration-layout">
                <aside class="integration-controls">
                    <AccountCard state=state calendar=calendar/>
                    <PlanControls state=state plan=plan/>
                </aside>
                <div class="integration-results">
                    <div class="integration-metrics">
                        <div><span><T text="Observed contributions"/></span><strong data-stat="baseline">{move||current_snapshot(state,&calendar.get()).map(|snapshot|snapshot.observed_total().to_string()).unwrap_or_else(||"—".into())}</strong></div>
                        <div><span><T text="Estimated added commits"/></span><strong data-stat="add">{move||plan.get().ok().flatten().map(|plan|plan.summary.requested_commits.to_string()).unwrap_or_else(||"—".into())}</strong></div>
                        <div><span><T text="Predicted matching dates"/></span><strong data-stat="matches">{move||plan.get().ok().flatten().map(|plan|format!("{}/{}",plan.summary.matching_days,plan.summary.known_days)).unwrap_or_else(||"—".into())}</strong></div>
                    </div>
                    <div class="integration-graphs">
                        <section class="integration-graph"><div><h3><T text="Actual GitHub contributions"/></h3><label class="generator-check api-palette"><input type="checkbox" aria-label=move || tr(state.language.get(), "Use API colors") prop:checked=move||state.api_palette.get() on:change=move|event|state.api_palette.set(event_target_checked(&event))/><T text="API colors"/></label></div>
                            {move||{let cal=calendar.get();let snapshot=current_snapshot(state,&cal);view!{<CalendarGraph kind=GraphKind::Actual calendar=cal target=target.get() snapshot=snapshot plan=None api_palette=state.api_palette.get()/>}}}
                        </section>
                        <section class="integration-graph"><div><h3><T text="Target design"/></h3><span><T text="Your editable artwork"/></span></div>
                            {move||view!{<CalendarGraph kind=GraphKind::Target calendar=calendar.get() target=target.get() snapshot=None plan=None/>}}
                        </section>
                        <section class="integration-graph"><div><h3><T text="Estimated after planned commits"/></h3><span><T text="Model prediction"/></span></div>
                            {move||view!{<CalendarGraph kind=GraphKind::Forecast calendar=calendar.get() target=target.get() snapshot=None plan=plan.get().ok().flatten()/>}}
                        </section>
                    </div>
                    <div class="integration-plan-status">
                        {move||match plan.get(){
                            Err(error)=>view!{<div class="integration-error" role="status">{error}</div>}.into_any(),
                            Ok(None)=>view!{<p class="generator-note"><T text="Actual contribution data is required to estimate additions. Future dates and missing observations stay unresolved."/></p>}.into_any(),
                            Ok(Some(plan))=>{
                                let messages=summary_messages(&plan, state.language.get());
                                let ready=plan.summary.within_generation_limits;
                                let no_changes=plan.summary.requested_commits==0;
                                view!{
                                    <div class="plan-result" class:ready=ready>
                                        <strong data-plan-ready=ready.to_string()>{if ready{tr(state.language.get(),"Within planning limits")}else if no_changes{tr(state.language.get(),"No commits requested or eligible")}else{tr(state.language.get(),"Plan requires review")}}</strong>
                                        <div><span>{format!("{} dates with additions",plan.summary.dates_with_additions)}</span>
                                            <button class="button compact plan-view-dates" aria-label=move || tr(state.language.get(), "View commit plan dates") on:click=move|_|{
                                                if let Some(table)=web_sys::window().and_then(|window|window.document()).and_then(|document|document.get_element_by_id("commit-plan-table")){table.scroll_into_view();}
                                            }><T text="View dates ↓"/></button></div>
                                    </div>
                                    <div class="plan-messages">{messages.into_iter().map(|message|view!{<p>{message}</p>}).collect_view()}</div>
                                }.into_any()
                            }
                        }}
                        <p class="generator-note"><T text="GitHub assigns contribution levels relative to calendar activity. Forecasts are estimates, not guaranteed colors. Planning does not create or push Git history."/></p>
                    </div>
                    <PlanTable state=state plan=plan/>
                </div>
            </div>
            <footer class="generator-dialog-footer">
                <span role="status">{move||{let message=state.export_status.get();if message.is_empty(){tr(state.language.get(),"Preview and download a plan before repository generation.")}else{tr(state.language.get(), &message)}}}</span>
                <div><button class="button secondary" on:click=move|_|state.open.set(false)><T text="Close"/></button>
                    <button class="button primary" aria-label=move || tr(state.language.get(), "Download commit plan") disabled=move||!matches!(plan.get(),Ok(Some(_)))
                        on:click=move|_|{
                            if let Ok(Some(plan))=plan.get_untracked(){
                                let result=serde_json::to_string_pretty(&plan).map_err(|_|()).and_then(|json|download_json("github-pixel-studio-commit-plan.json",&json).map_err(|_|()));
                                state.export_status.set(if result.is_ok(){"Commit plan downloaded".into()}else{"Could not download commit plan".into()});
                            }
                        }><T text="Download plan JSON"/></button>
                </div>
            </footer>
        </dialog>
    }
}
