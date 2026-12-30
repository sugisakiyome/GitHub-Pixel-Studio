use crate::{
    color,
    i18n::{Language, T, date_label, day_name, month_name, tr},
    studio::{Studio, download_json},
};
use contribution_core::{
    Calendar,
    github::{ApiError, ContributionSnapshot},
    planner::{
        BlendMode, CommitPlan, DEFAULT_DAILY_LIMIT, DEFAULT_TOTAL_LIMIT, MAX_DAILY_LIMIT,
        MAX_TOTAL_LIMIT, ModelKind, Outcome, PlanSettings, Thresholds, build_plan,
    },
};
use gloo_net::http::Request;
use leptos::{html, prelude::*};
use pixel_core::{Level, PixelArt, Point};
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue};

#[path = "tutorial.rs"]
mod tutorial;
const TOUR_KEY: &str = "github-pixel-studio.desktop-tour.v1";
const GUIDE_KEY: &str = "github-pixel-studio.github-guide.v1";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct LocalStatus {
    product: String,
    configured: bool,
    git_version: Option<String>,
    version: String,
    portable: bool,
    #[serde(default)]
    desktop: bool,
    #[serde(default)]
    login: Option<String>,
    #[serde(default)]
    client_id_configured: bool,
}

impl LocalStatus {
    fn supported_git(&self) -> Option<&str> {
        let version = self.git_version.as_deref()?;
        let mut parts = version.split('.');
        let major = parts.next()?.parse::<u32>().ok()?;
        let minor = parts.next()?.parse::<u32>().ok()?;
        ((major, minor) >= (2, 28)).then_some(version)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Environment {
    Checking,
    Available(LocalStatus),
    Unavailable,
}

impl Environment {
    fn can_fetch(&self) -> bool {
        matches!(self, Self::Available(status) if status.configured)
    }

    fn can_generate(&self) -> bool {
        matches!(self, Self::Available(status) if status.configured && status.supported_git().is_some())
    }
}

fn guide_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[cfg(test)]
mod environment_tests {
    use super::*;

    fn available(configured: bool, git_version: Option<&str>) -> Environment {
        Environment::Available(LocalStatus {
            product: "GitHub Pixel Studio".into(),
            configured,
            git_version: git_version.map(str::to_owned),
            version: "0.1.0".into(),
            portable: true,
            desktop: false,
            login: None,
            client_id_configured: false,
        })
    }

    #[test]
    fn credentials_enable_fetch_without_git_but_generation_requires_supported_git() {
        for version in [None, Some("2.27.9"), Some("invalid")] {
            let state = available(true, version);
            assert!(state.can_fetch());
            assert!(!state.can_generate());
        }
        for version in ["2.28.0", "2.51.0.windows.1", "3.0.0"] {
            assert!(available(true, Some(version)).can_generate());
            assert!(!available(false, Some(version)).can_generate());
        }
        assert!(!available(false, None).can_fetch());
        assert!(!Environment::Unavailable.can_generate());
        assert!(!Environment::Checking.can_fetch());
    }

    #[test]
    fn environment_response_matches_portable_status_contract() {
        let status: LocalStatus = serde_json::from_str(r#"{"product":"GitHub Pixel Studio","configured":true,"git_version":"2.28.0","version":"0.1.0","portable":true}"#).unwrap();
        assert!(Environment::Available(status).can_generate());
        let missing: LocalStatus = serde_json::from_str(r#"{"product":"GitHub Pixel Studio","configured":true,"git_version":null,"version":"0.1.0","portable":false}"#).unwrap();
        assert!(Environment::Available(missing.clone()).can_fetch());
        assert!(!Environment::Available(missing).can_generate());
    }
}

#[derive(Clone, Copy)]
pub struct Integration {
    pub open: RwSignal<bool>,
    snapshot: RwSignal<Option<ContributionSnapshot>>,
    loading: RwSignal<bool>,
    error: RwSignal<String>,
    request_id: RwSignal<u64>,
    model: RwSignal<ModelKind>,
    blend: RwSignal<BlendMode>,
    fixed: RwSignal<[u32; 4]>,
    total: RwSignal<u32>,
    daily: RwSignal<u32>,
    show_all: RwSignal<bool>,
    api_palette: RwSignal<bool>,
    export_status: RwSignal<String>,
    language: RwSignal<Language>,
    environment: RwSignal<Environment>,
    guide_open: RwSignal<bool>,
    prepared: RwSignal<bool>,
    reviewed: RwSignal<bool>,
    login_code: RwSignal<String>,
    login_uri: RwSignal<String>,
    login_status: RwSignal<String>,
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
            blend: RwSignal::new(BlendMode::default()),
            fixed: RwSignal::new(Thresholds::default().minimums()),
            total: RwSignal::new(DEFAULT_TOTAL_LIMIT),
            daily: RwSignal::new(DEFAULT_DAILY_LIMIT),
            show_all: RwSignal::new(false),
            api_palette: RwSignal::new(false),
            export_status: RwSignal::new(String::new()),
            language,
            environment: RwSignal::new(Environment::Unavailable),
            login_code: RwSignal::new(String::new()),
            login_uri: RwSignal::new(String::new()),
            login_status: RwSignal::new(String::new()),
            prepared: RwSignal::new(false),
            reviewed: RwSignal::new(false),
            guide_open: RwSignal::new(
                guide_storage()
                    .and_then(|storage| storage.get_item(GUIDE_KEY).ok().flatten())
                    .as_deref()
                    != Some("collapsed"),
            ),
        }
    }

    fn check_environment(self) {
        if self.environment.get_untracked() == Environment::Checking {
            return;
        }
        self.environment.set(Environment::Checking);
        leptos::task::spawn_local(async move {
            let environment = match Request::get("/api/github/status").send().await {
                Ok(response) if response.ok() => match response.json::<LocalStatus>().await {
                    Ok(status) if status.product == "GitHub Pixel Studio" => {
                        Environment::Available(status)
                    }
                    _ => Environment::Unavailable,
                },
                _ => Environment::Unavailable,
            };
            let key = if matches!(&environment, Environment::Available(status) if status.desktop) {
                TOUR_KEY
            } else {
                GUIDE_KEY
            };
            self.guide_open.set(
                guide_storage()
                    .and_then(|s| s.get_item(key).ok().flatten())
                    .as_deref()
                    != Some("collapsed"),
            );
            self.environment.set(environment);
        });
    }

    fn desktop(self) -> bool {
        matches!(self.environment.get(), Environment::Available(status) if status.desktop)
    }

    fn start_login(self) {
        if self.login_status.get_untracked() == "pending" {
            return;
        }
        self.login_status.set("pending".into());
        self.error.set(String::new());
        leptos::task::spawn_local(async move {
            let result = async {
                let response = Request::post("/api/github/login/start")
                    .send()
                    .await
                    .map_err(|_| {
                        tr(
                            self.language.get_untracked(),
                            "Could not start GitHub sign-in.",
                        )
                    })?;
                if !response.ok() {
                    return Err(response
                        .json::<ApiError>()
                        .await
                        .map(|error| error.message)
                        .unwrap_or_else(|_| {
                            tr(
                                self.language.get_untracked(),
                                "Could not start GitHub sign-in.",
                            )
                        }));
                }
                #[derive(Deserialize)]
                struct Start {
                    user_code: String,
                    verification_uri: String,
                    interval: u64,
                }
                let start = response.json::<Start>().await.map_err(|_| {
                    tr(
                        self.language.get_untracked(),
                        "The local backend returned an invalid login response.",
                    )
                })?;
                self.login_code.set(start.user_code);
                self.login_uri.set(start.verification_uri);
                let mut interval = start.interval.max(1);
                loop {
                    gloo_timers::future::TimeoutFuture::new((interval * 1000) as u32).await;
                    let poll = Request::get("/api/github/login/poll")
                        .send()
                        .await
                        .map_err(|_| {
                            tr(
                                self.language.get_untracked(),
                                "Could not poll GitHub sign-in.",
                            )
                        })?;
                    if !poll.ok() {
                        return Err(poll
                            .json::<ApiError>()
                            .await
                            .map(|error| error.message)
                            .unwrap_or_else(|_| {
                                tr(self.language.get_untracked(), "GitHub sign-in failed.")
                            }));
                    }
                    #[derive(Deserialize)]
                    struct Poll {
                        status: String,
                        interval: Option<u64>,
                    }
                    let body = poll.json::<Poll>().await.map_err(|_| {
                        tr(
                            self.language.get_untracked(),
                            "The local backend returned an invalid login response.",
                        )
                    })?;
                    if body.status == "authorized" {
                        return Ok(());
                    }
                    if let Some(next) = body.interval {
                        interval = next.max(1);
                    }
                }
            }
            .await;
            self.login_status.set(String::new());
            self.login_code.set(String::new());
            match result {
                Ok(()) => {
                    self.error.set(String::new());
                    self.check_environment();
                }
                Err(error) => self.error.set(tr(self.language.get_untracked(), &error)),
            }
        });
    }

    fn logout(self) {
        leptos::task::spawn_local(async move {
            if !matches!(Request::post("/api/github/logout").send().await,Ok(response) if response.ok())
            {
                self.error.set(tr(
                    self.language.get_untracked(),
                    "Sign-out failed. Please retry.",
                ));
                return;
            }
            self.request_id.update(|id| *id = id.wrapping_add(1));
            self.loading.set(false);
            self.error.set(String::new());
            self.snapshot.set(None);
            self.check_environment();
        });
    }

    fn toggle_guide(self) {
        let open = !self.guide_open.get_untracked();
        self.guide_open.set(open);
        if let Some(storage) = guide_storage() {
            let _ = storage.set_item(
                if self.desktop() { TOUR_KEY } else { GUIDE_KEY },
                if open { "expanded" } else { "collapsed" },
            );
        }
    }

    pub fn fetch(self, calendar: Calendar) {
        if !self.environment.get_untracked().can_fetch() {
            return;
        }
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
        self.reviewed.set(false);
        self.loading.set(true);
        self.error.set(String::new());
        self.export_status.set(String::new());
        self.snapshot.set(None);
        leptos::task::spawn_local(async move {
            let url = format!("/api/github/calendar?start={start}&end={end}&refresh=true");
            let result=match Request::get(&url).send().await {
                Ok(response) if response.ok() => response.json::<ContributionSnapshot>().await.map_err(|_| tr(self.language.get_untracked(), "The local backend returned an invalid calendar. Start the API server and retry.")),
                Ok(response) => {
                    if response.status()==401 && self.request_id.get_untracked()==id {self.check_environment();}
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
            blend: self.blend.get(),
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
    let month_labels = months.clone();
    view! {
        <svg id=kind.id() class="integration-grid" role="img" aria-label=move || tr(language.get(), kind.label())
            viewBox=format!("0 0 {} 108",left+width*step+3)>
            {move || month_labels.iter().map(|(x,name)| { let name=(*name).to_owned(); view!{<text class="preview-label" x={left+x*step} y="13">{month_name(language.get(), &name)}</text>} }).collect_view()}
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
            <label class="generator-field"><T text="Contribution mode"/>
                <select id="contribution-blend" prop:value=move||if state.blend.get()==BlendMode::Additive{"add"}else{"target"}
                    on:change=move|ev|state.blend.set(if event_target_value(&ev)=="add"{BlendMode::Additive}else{BlendMode::Target})>
                    <option value="target"><T text="Match target (fill gaps)"/></option>
                    <option value="add"><T text="Add to existing"/></option>
                </select>
            </label>
            <p class="generator-note">{move||tr(language.get(), if state.blend.get()==BlendMode::Target{
                "Add only the shortfall. Darker days stay dark."
            }else{"Add the full pixel count, even on dark days. Blank pixels add nothing."})}</p>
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
            <p class="generator-note">{move || format!("{}: {MAX_TOTAL_LIMIT} · {MAX_DAILY_LIMIT}", tr(language.get(), "Hard limits (total / per date)"))}</p>
        </section>
    }
}

#[component]
fn EnvironmentCard(state: Integration) -> impl IntoView {
    let language = state.language;
    view! {
        <div class="environment-card">
            <div class="environment-heading">
                <strong><T text="Local environment"/></strong>
                <button class="button compact secondary" aria-label=move||tr(language.get(), "Check environment again")
                    disabled=move||state.environment.get()==Environment::Checking
                    on:click=move |_|state.check_environment()><T text="Check again"/></button>
            </div>
            <div class="environment-status" role="status">
                {move||match state.environment.get(){
                    Environment::Checking=>view!{<p><T text="Checking local environment…"/></p>}.into_any(),
                    Environment::Unavailable=>view!{<p class="environment-warning"><T text="Local server unavailable. You can continue editing artwork offline."/></p>}.into_any(),
                    Environment::Available(status)=>{
                        let version=status.version.clone();
                        let git=status.supported_git().map(str::to_owned);
                        view!{
                            <div class="environment-version">{move||format!("{} {}",tr(language.get(), if status.desktop{"Desktop app"}else if status.portable{"Portable app"}else{"Local server"}),version)}</div>
                            <div class="environment-row" class:environment-ready=status.configured class:environment-warning=!status.configured><i></i>
                                {move||{
                                    if status.configured {
                                        status.login.clone().map(|login| format!("{} @{}", tr(language.get(), "Signed in as"), login)).unwrap_or_else(|| tr(language.get(), "GitHub credential configured"))
                                    } else {
                                        tr(language.get(), "GitHub sign-in required")
                                    }
                                }}
                            </div>
                            {if let Some(git)=git{view!{<div class="environment-row environment-ready"><i></i>{format!("Git {git}")}</div>}.into_any()}else{view!{<div class="environment-row environment-warning"><i></i><T text="Git 2.28+ required for export"/></div>}.into_any()}}
                        }.into_any()
                    }
                }}
            </div>
            <button class="environment-guide-toggle" aria-expanded=move||state.guide_open.get().to_string()
                on:click=move |_|state.toggle_guide()>
                <span>{move||if state.guide_open.get(){"▾"}else{"▸"}}</span><T text="Getting started"/>
            </button>
            <Show when=move||state.guide_open.get() && !state.desktop()>
                <div class="environment-guide">
                    <p class="generator-note"><T text="Drawing and saving artwork work without Git or a GitHub account."/></p>
                    <p class="generator-note"><T text="To read your contributions, sign in with GitHub CLI (gh auth login) and launch the local app with --use-gh, or set GITHUB_TOKEN before launch."/></p>
                    <p class="generator-note"><T text="For repository export, install Git 2.28 or newer and restart GitHub Pixel Studio."/></p>
                    <div class="environment-links">
                        <Show when=move||!state.desktop()>
                            <a href="https://cli.github.com/" target="_blank" rel="noopener noreferrer"><T text="Get GitHub CLI"/> " ↗"</a>
                        </Show>
                        <a href="https://git-scm.com/downloads" target="_blank" rel="noopener noreferrer"><T text="Get Git"/> " ↗"</a>
                    </div>
                </div>
            </Show>
        </div>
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
                view!{<div class="account-empty"><span class="account-avatar">"GH"</span><div><strong><T text="No snapshot"/></strong><span>{move||tr(language.get(), if state.desktop(){"Sign in with GitHub"}else{"Use your local GitHub credential"})}</span></div></div>}.into_any()
            }}
            <p class="generator-note"><T text="Read-only access to the signed-in account. Visibility depends on the authorized credential."/></p>
            <Show when=move||state.desktop()>
                <div id="studio-login" class="desktop-login">
                    <Show when=move||!state.environment.with(Environment::can_fetch)>
                        <button class="button primary" aria-label=move||tr(language.get(),"Sign in with GitHub")
                            disabled=move||state.login_status.get()=="pending" || !matches!(state.environment.get(), Environment::Available(status) if status.client_id_configured)
                            on:click=move |_|state.start_login()>
                            {move||tr(language.get(), if state.login_status.get()=="pending"{"Waiting for GitHub…"}else{"Sign in with GitHub"})}
                        </button>
                        <Show when=move||matches!(state.environment.get(), Environment::Available(status) if !status.client_id_configured)>
                            <p class="generator-note"><T text="A GitHub OAuth App client ID is required. Set GITHUB_PIXEL_STUDIO_CLIENT_ID or oauth.json before signing in."/></p>
                        </Show>
                        <Show when=move||!state.login_code.get().is_empty()>
                            <p class="login-code">{move||state.login_code.get()}</p>
                            <p class="generator-note">{move||format!("{} {}", tr(language.get(), "Enter this code at"), state.login_uri.get())}</p>
                        </Show>
                    </Show>
                    <Show when=move||state.environment.with(Environment::can_fetch)>
                        <button class="button secondary" aria-label=move||tr(language.get(),"Sign out of GitHub") on:click=move |_|state.logout()><T text="Sign out"/></button>
                    </Show>
                </div>
            </Show>
            <EnvironmentCard state=state/>
            <button id="studio-fetch" class="button secondary integration-fetch" aria-label=move || tr(language.get(), "Fetch GitHub contributions")
                disabled=move||state.loading.get()||calendar.get().start().is_none()||!state.environment.with(Environment::can_fetch)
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
                            <thead><tr><th><T text="Date"/></th><th><T text="Current"/></th><th>{move||tr(language.get(),if state.blend.get()==BlendMode::Additive{"Artwork"}else{"Target"})}</th><th><T text="Add"/></th><th><T text="Estimated"/></th><th><T text="Status"/></th></tr></thead>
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

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct RemoteRepo {
    owner: String,
    name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct GitAuthor {
    name: String,
    email: String,
    message: String,
    offset_minutes: i32,
    hour: u32,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
struct GenerationRequest {
    plan: CommitPlan,
    author: GitAuthor,
    confirmed: bool,
}

fn download_bundle(bytes: &[u8]) -> Result<(), JsValue> {
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("application/octet-stream");
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    let result = (|| -> Result<(), JsValue> {
        let document = web_sys::window()
            .and_then(|w| w.document())
            .ok_or(JsValue::NULL)?;
        let anchor: web_sys::HtmlAnchorElement = document.create_element("a")?.dyn_into()?;
        anchor.set_href(&url);
        anchor.set_download("pixel-studio-artwork.bundle");
        anchor.click();
        Ok(())
    })();
    let _ = web_sys::Url::revoke_object_url(&url);
    result
}

#[component]
fn RepositoryExport(
    plan: Memo<Result<Option<CommitPlan>, String>>,
    state: Integration,
) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let message = RwSignal::new("GitHub Pixel Studio artwork".to_owned());
    let offset = RwSignal::new("0".to_owned());
    let hour = RwSignal::new("12".to_owned());
    let approved = RwSignal::new(None::<GenerationRequest>);
    let busy = RwSignal::new(false);
    let status = RwSignal::new(String::new());
    let generation_id = RwSignal::new(String::new());
    let generated_commits = RwSignal::new(0u64);
    let owner = RwSignal::new(String::new());
    let repo_name = RwSignal::new(String::new());
    let create_repo = RwSignal::new(true);
    let private_repo = RwSignal::new(true);
    let push_confirmed = RwSignal::new(false);
    let repos = RwSignal::new(Vec::<RemoteRepo>::new());
    Effect::new(move |_| {
        let _ = (
            repo_name.get(),
            create_repo.get(),
            private_repo.get(),
            owner.get(),
        );
        push_confirmed.set(false);
    });
    let request = Memo::new(move |_| {
        if !state.environment.with(Environment::can_generate) {
            return None;
        }
        let plan = plan.get().ok().flatten()?;
        if !plan.summary.within_generation_limits || plan.summary.requested_commits == 0 {
            return None;
        }
        let author = GitAuthor {
            name: name.get(),
            email: email.get(),
            message: {
                let value = message.get();
                if value == "GitHub Pixel Studio artwork" {
                    tr(language.get(), &value)
                } else {
                    value
                }
            },
            offset_minutes: offset.get().parse().ok()?,
            hour: hour.get().parse().ok()?,
        };
        if author.name.trim().is_empty()
            || !author.email.contains('@')
            || author.message.trim().is_empty()
            || !(-720..=840).contains(&author.offset_minutes)
            || author.hour > 23
        {
            return None;
        }
        Some(GenerationRequest {
            plan,
            author,
            confirmed: true,
        })
    });
    let confirmed = move || {
        request
            .get()
            .is_some_and(|request| approved.get().as_ref() == Some(&request))
    };
    Effect::new(move |_| {
        let current = request.get();
        if !generation_id.get_untracked().is_empty() {
            state.prepared.set(false);
            generation_id.set(String::new());
            push_confirmed.set(false);
            status.set("Plan changed. Generate the history again.".into());
        }
        if !state.open.get() || approved.get_untracked() != current {
            approved.set(None);
        }
    });
    view! {
        <section class="repository-export" id="repository-export">
            <h3><T text="Generate Git repository"/></h3>
            <p class="generator-note">{move||tr(language.get(), if state.desktop(){"Review the date distribution above. Generate a verified history, then publish it to GitHub from this window."}else{"Review the date distribution above. Generate a verified, standalone Git bundle locally, then clone and push it yourself."})}</p>
            <Show when=move||!state.environment.with(Environment::can_generate)>
                <div class="repository-environment-warning" role="status">{move||tr(language.get(),match state.environment.get(){
                    Environment::Checking=>"Checking local environment…",
                    Environment::Unavailable=>"Start the local app to generate a repository.",
                    Environment::Available(status) if status.supported_git().is_none()=>"Install Git 2.28 or newer and restart GitHub Pixel Studio.",
                    Environment::Available(_)=>"GitHub sign-in required",
                })}</div>
            </Show>
            <div class="repository-fields">
                <label class="generator-field"><T text="Author name"/><input class="generator-text-input" aria-label=move || tr(language.get(), "Git author name") maxlength="254" prop:value=move||name.get() on:input=move|ev|name.set(event_target_value(&ev)) disabled=move||busy.get()/></label>
                <label class="generator-field"><T text="Author email (linked to GitHub)"/><input class="generator-text-input" aria-label=move || tr(language.get(), "Git author email") type="email" maxlength="254" prop:value=move||email.get() on:input=move|ev|email.set(event_target_value(&ev)) disabled=move||busy.get()/></label>
                <label class="generator-field repository-message"><T text="Commit message"/><input class="generator-text-input" aria-label=move || tr(language.get(), "Git commit message") maxlength="1024" prop:value=move||{let value=message.get();if value=="GitHub Pixel Studio artwork"{tr(language.get(), &value)}else{value}} on:input=move|ev|message.set(event_target_value(&ev)) disabled=move||busy.get()/></label>
                <label class="generator-field"><T text="Local commit hour (0–23)"/><input class="generator-text-input" aria-label=move || tr(language.get(), "Git commit hour") type="number" min="0" max="23" prop:value=move||hour.get() on:input=move|ev|hour.set(event_target_value(&ev)) disabled=move||busy.get()/></label>
                <label class="generator-field"><T text="UTC offset in minutes"/><input class="generator-text-input" aria-label=move || tr(language.get(), "Git UTC offset") type="number" min="-720" max="840" prop:value=move||offset.get() on:input=move|ev|offset.set(event_target_value(&ev)) disabled=move||busy.get()/></label>
            </div>
            <p class="generator-note"><T text="Use an email verified on your GitHub account, or its GitHub-provided private noreply email. UTC+08:00 is 480 minutes."/></p>
            <div class="repository-review">
                {move||match plan.get(){Ok(Some(p))=>format!("{} {} · {} {} · @{}",p.summary.requested_commits,tr(language.get(),"commits"),p.summary.dates_with_additions,tr(language.get(),"dates"),p.profile.login),_=>tr(language.get(),"Fetch contributions and calculate a plan first.")}}
                <label class="generator-check"><input type="checkbox" aria-label=move || tr(language.get(), "Confirm repository generation") prop:checked=confirmed disabled=move||request.get().is_none()||busy.get()
                    on:change=move|ev|approved.set(if event_target_checked(&ev){request.get_untracked()}else{None})/><T text="I reviewed the plan, identity and commit times, and approve local generation."/></label>
            </div>
            <button class="button primary" aria-label=move || tr(language.get(), if state.desktop(){"Generate verified history"}else{"Generate and download repository"}) disabled=move||!confirmed()||busy.get() on:click=move|_|{
                let Some(payload)=request.get_untracked() else{return};
                if approved.get_untracked().as_ref()!=Some(&payload)||busy.get_untracked(){return;}
                busy.set(true);approved.set(None);status.set(tr(language.get_untracked(), "Generating and verifying Git history…"));
                let desktop=state.desktop();
                leptos::task::spawn_local(async move {
                    let result = async {
                        if desktop {
                            let response = Request::post("/api/git/prepare").json(&payload).map_err(|_|tr(language.get_untracked(), "Could not encode generation request."))?.send().await.map_err(|_|tr(language.get_untracked(), "Could not reach the local Git backend."))?;
                            if !response.ok(){return Err(tr(language.get_untracked(), &response.json::<ApiError>().await.map(|e|e.message).unwrap_or_else(|_|"Repository generation failed.".into())));}
                            #[derive(Deserialize)]
                            struct Prepared { generation_id: String, commits: u64, login: String }
                            let prepared=response.json::<Prepared>().await.map_err(|_|tr(language.get_untracked(),"Could not read the generated history."))?;
                            if request.get_untracked().as_ref()!=Some(&payload) {
                                return Err(tr(language.get_untracked(),"Plan changed. Generate the history again."));
                            }
                            push_confirmed.set(false);
                            state.prepared.set(true);generation_id.set(prepared.generation_id);
                            generated_commits.set(prepared.commits);
                            owner.set(prepared.login);
                            return Ok(tr(language.get_untracked(), "Verified Git history is ready to publish."));
                        }
                        let response = Request::post("/api/git/generate").json(&payload).map_err(|_|tr(language.get_untracked(), "Could not encode generation request."))?.send().await.map_err(|_|tr(language.get_untracked(), "Could not reach the local Git backend."))?;
                        if !response.ok(){return Err(tr(language.get_untracked(), &response.json::<ApiError>().await.map(|e|e.message).unwrap_or_else(|_|"Repository generation failed.".into())));}
                        let bytes=response.binary().await.map_err(|_|tr(language.get_untracked(), "Could not read the Git bundle."))?;
                        download_bundle(&bytes).map_err(|_|tr(language.get_untracked(), "Could not download the Git bundle."))?;
                        Ok(tr(language.get_untracked(), "Verified Git bundle downloaded."))
                    }.await;
                    busy.set(false);status.set(result.unwrap_or_else(|e|tr(language.get_untracked(), &e)));
                });
            }>{move||tr(language.get(), if busy.get(){"Generating…"}else if state.desktop(){"Generate verified history"}else{"Generate & download bundle"})}</button>
            <p class="repository-export-status" role="status">{move||tr(language.get(), &status.get())}</p>
            <Show when=move||state.desktop() && !generation_id.get().is_empty()>
                <div id="studio-publish" class="desktop-publish">
                    <h3><T text="Publish to GitHub"/></h3>
                    <p class="generator-note"><T text="Git will retry network failures automatically, then check the GitHub API."/></p>
                    <p class="generator-note">{move||format!("{} {} · {} {}", generated_commits.get(), tr(language.get(),"commits"), tr(language.get(),"Target branch"), "main")}</p>
                    <label class="generator-check"><input type="checkbox" aria-label=move||tr(language.get(),"Create a new repository") prop:checked=move||create_repo.get() on:change=move|ev|create_repo.set(event_target_checked(&ev))/><T text="Create a new repository"/></label>
                    <label class="generator-field"><T text="Repository name"/><input class="generator-text-input" aria-label=move||tr(language.get(),"GitHub repository name") maxlength="100" prop:value=move||repo_name.get() on:input=move|ev|repo_name.set(event_target_value(&ev))/></label>
                    <Show when=move||create_repo.get()>
                        <label class="generator-check"><input type="checkbox" aria-label=move||tr(language.get(),"Private repository") prop:checked=move||private_repo.get() on:change=move|ev|private_repo.set(event_target_checked(&ev))/><T text="Private repository"/></label>
                    </Show>
                    <Show when=move||!create_repo.get()>
                        <button class="button secondary" on:click=move |_|{
                            leptos::task::spawn_local(async move {
                                if let Ok(response)=Request::get("/api/github/repos").send().await
                                    && response.ok()
                                    && let Ok(list)=response.json::<Vec<RemoteRepo>>().await {
                                    repos.set(list);
                                }
                            });
                        }><T text="Load my repositories"/></button>
                        <select aria-label=move||tr(language.get(),"Choose a repository") on:change=move|ev|repo_name.set(event_target_value(&ev))>
                            <option value="">{move||tr(language.get(),"Choose a repository")}</option>
                            {move||repos.get().into_iter().map(|repo| view!{<option value=repo.name.clone()>{format!("{}/{}", repo.owner, repo.name)}</option>}).collect_view()}
                        </select>
                    </Show>
                    <p class="generator-note">{move||format!("{} https://github.com/{}/{} · main", tr(language.get(),"Push target"), owner.get(), repo_name.get())}</p>
                    <label class="generator-check"><input type="checkbox" aria-label=move||tr(language.get(),"Confirm GitHub push") prop:checked=move||push_confirmed.get() on:change=move|ev|push_confirmed.set(event_target_checked(&ev))/><T text="I confirm this push to the repository and branch shown above. The app will not force-push."/></label>
                    <button class="button primary" aria-label=move||tr(language.get(),"Push to GitHub") disabled=move||busy.get()||!push_confirmed.get()||repo_name.get().trim().is_empty() on:click=move |_|{
                        if !push_confirmed.get_untracked()||busy.get_untracked(){return;}
                        busy.set(true);push_confirmed.set(false);status.set(tr(language.get_untracked(),"Pushing verified history to GitHub…"));
                        let payload=serde_json::json!({
                            "generation_id": generation_id.get_untracked(),
                            "owner": owner.get_untracked(),
                            "name": repo_name.get_untracked(),
                            "branch": "main",
                            "confirmed": true,
                            "create": create_repo.get_untracked(),
                            "private": private_repo.get_untracked()
                        });
                        leptos::task::spawn_local(async move {
                            let result=async {
                                let response=Request::post("/api/git/publish").json(&payload).map_err(|_|tr(language.get_untracked(),"Could not encode publish request."))?.send().await.map_err(|_|tr(language.get_untracked(),"Could not reach the local Git backend."))?;
                                let lang=language.get_untracked();
                                if !response.ok(){
                                    let Ok(error)=response.json::<ApiError>().await else{return Err(tr(lang,"GitHub push failed."))};
                                    let message=tr(lang,&error.message);
                                    if error.code=="created_push_failed" {
                                        if payload["name"].as_str()==Some(repo_name.get_untracked().as_str()){
                                            create_repo.set(false);
                                        }
                                        return Err(format!("{} {message}", tr(lang,"Repository created. Retry using this existing repository.")));
                                    }
                                    return Err(message);
                                }
                                let result=response.json::<serde_json::Value>().await.unwrap_or_default();
                                let method=match result["transport"].as_str(){
                                    Some("system-proxy")=>tr(lang,"System proxy"),
                                    Some("github-api")=>"GitHub API".to_owned(),
                                    _=>"Git".to_owned()
                                };
                                Ok(format!("{} ({method})",tr(lang,"Verified history pushed to GitHub.")))
                            }.await;
                            busy.set(false);status.set(result.unwrap_or_else(|e|tr(language.get_untracked(), &e)));
                        });
                    }><T text="Push to GitHub"/></button>
                </div>
            </Show>
            <details><summary><T text="Clone and publish manually"/></summary>
                <p class="generator-note"><T text="Create a new, empty GitHub repository owned by you; replace the remote URL below with its URL. Review the history before pushing to its default branch."/></p>
                <pre>"git clone pixel-studio-artwork.bundle pixel-artwork\ncd pixel-artwork\ngit log --stat\ngit remote set-url origin https://github.com/YOU/NEW-REPO.git\ngit push -u origin main"</pre>
                <p class="generator-note"><T text="GitHub can take time to refresh contributions. Existing contributions and GitHub’s color scale affect the final graph."/></p>
            </details>
        </section>
    }
}

#[component]
pub fn GithubDialog(
    studio: Studio,
    state: Integration,
    calendar: Memo<Calendar>,
    target: Memo<PixelArt>,
) -> impl IntoView {
    let dialog_ref = NodeRef::<html::Dialog>::new();
    Effect::new(move |_| {
        if state.open.get() {
            state.check_environment();
        }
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
        // A stroke only needs the editor and its preview while the panel is closed.
        if !state.open.get() {
            return Ok(None);
        }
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
            <div class="github-header-actions"><span class="live-indicator"><i></i><T text="Read-only"/></span><button class="icon-button" aria-label=move || tr(state.language.get(), "Close GitHub panel") on:click=move|_|state.open.set(false)>"×"</button></div>
            </header>
            <Show when=move||state.open.get() && state.desktop() && state.guide_open.get()>
                <tutorial::Tutorial state=state calendar=calendar/>
            </Show>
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
                    <Show when=move || state.open.get()>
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
                    </Show>
                    <PlanTable state=state plan=plan/>
                    <RepositoryExport plan=plan state=state/>
                </div>
            </div>
            <footer class="generator-dialog-footer">
                <span role="status">{move||{let message=state.export_status.get();if message.is_empty(){tr(state.language.get(),"Preview and download a plan before repository generation.")}else{tr(state.language.get(), &message)}}}</span>
                <div><button class="button secondary" on:click=move|_|state.open.set(false)><T text="Close"/></button>
                    <button class="button secondary" aria-label=move || tr(state.language.get(), "Review repository export") on:click=move|_|{
                        state.reviewed.set(true);if let Some(export)=web_sys::window().and_then(|window|window.document()).and_then(|document|document.get_element_by_id("repository-export")){export.scroll_into_view();}
                    }>{move||tr(state.language.get(),if state.desktop(){"Generate Git repository"}else{"Review repository export"})}" ↓"</button>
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
