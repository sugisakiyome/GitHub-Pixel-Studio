use crate::{
    color,
    i18n::{Language, T, tr},
    studio::Studio,
};
use contribution_core::Calendar;
use image_processing::{Fit, MAX_IMAGE_BYTES, Quantization, Settings, SourceImage, convert};
use leptos::{html, prelude::*};
use pixel_core::{
    Level, PixelArt,
    generators::{Pattern, PatternOptions, TextOptions, render_pattern, render_text},
};
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneratorTab {
    Image,
    Text,
    Patterns,
}

impl GeneratorTab {
    pub const ALL: [Self; 3] = [Self::Image, Self::Text, Self::Patterns];
    pub fn label(self) -> &'static str {
        match self {
            Self::Image => "Image",
            Self::Text => "Text",
            Self::Patterns => "Patterns",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Image => "Import image",
            Self::Text => "Generate lettering",
            Self::Patterns => "Pattern library",
        }
    }
}

#[component]
pub fn GeneratorIcon(tab: GeneratorTab) -> impl IntoView {
    let path = match tab {
        GeneratorTab::Image => "M4 4h16v16H4z M4 16l4-4 3 3 3-5 6 7 M15 8h.01",
        GeneratorTab::Text => "M4 5h16 M12 5v14 M8 19h8 M4 5v3 M20 5v3",
        GeneratorTab::Patterns => "M4 4h6v6H4z M14 4h6v6h-6z M4 14h6v6H4z M14 14h6v6h-6z",
    };
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d=path/></svg> }
}

struct LoadedImage {
    name: String,
    source: SourceImage,
    preview_url: Option<String>,
}

#[derive(Default)]
struct ImageLoad {
    token: u64,
    loading: bool,
    source: Option<LoadedImage>,
    error: Option<String>,
}

#[derive(Clone, Copy)]
struct Controls {
    image: RwSignal<ImageLoad>,
    image_settings: RwSignal<Settings>,
    text: RwSignal<String>,
    text_options: RwSignal<TextOptions>,
    pattern: RwSignal<Pattern>,
    pattern_options: RwSignal<PatternOptions>,
    transparent: RwSignal<bool>,
}

impl Controls {
    fn new() -> Self {
        Self {
            image: RwSignal::new(ImageLoad::default()),
            image_settings: RwSignal::new(Settings::default()),
            text: RwSignal::new("Pixel".into()),
            text_options: RwSignal::new(TextOptions::default()),
            pattern: RwSignal::new(Pattern::Heart),
            pattern_options: RwSignal::new(PatternOptions::default()),
            transparent: RwSignal::new(true),
        }
    }

    fn load_file(self, input: HtmlInputElement) {
        let file = input.files().and_then(|files| files.get(0));
        input.set_value("");
        let Some(file) = file else { return };
        let token = self
            .image
            .try_update(|state| {
                state.token = state.token.wrapping_add(1);
                state.loading = true;
                state.error = None;
                state.token
            })
            .unwrap_or(0);
        if file.size() > MAX_IMAGE_BYTES as f64 {
            self.image.update(|state| {
                state.loading = false;
                state.error = Some("Image file exceeds the 10 MiB limit.".into());
            });
            return;
        }
        leptos::task::spawn_local(async move {
            let bytes = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await;
            if self.image.with_untracked(|state| state.token != token) {
                return;
            }
            let result = bytes
                .map_err(|_| "Could not read image file.".to_owned())
                .and_then(|buffer| {
                    let array = js_sys::Uint8Array::new(&buffer);
                    SourceImage::decode(&array.to_vec()).map_err(|error| error.to_string())
                });
            if self.image.with_untracked(|state| state.token != token) {
                return;
            }
            self.image.update(|state| {
                state.loading = false;
                match result {
                    Ok(source) => {
                        if let Some(url) = state.source.take().and_then(|loaded| loaded.preview_url)
                        {
                            let _ = web_sys::Url::revoke_object_url(&url);
                        }
                        state.source = Some(LoadedImage {
                            name: file.name(),
                            source,
                            preview_url: web_sys::Url::create_object_url_with_blob(&file).ok(),
                        });
                        state.error = None;
                    }
                    Err(error) => state.error = Some(error),
                }
            });
        });
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Generated {
    name: String,
    art: PixelArt,
}

fn generate(
    tab: GeneratorTab,
    calendar: &Calendar,
    controls: Controls,
    language: Language,
) -> Result<Option<Generated>, String> {
    let (width, height, mask) = (calendar.width(), calendar.height(), calendar.mask());
    match tab {
        GeneratorTab::Image => controls.image.with(|state| {
            if state.loading {
                return Ok(None);
            }
            if let Some(error) = &state.error {
                return Err(error.clone());
            }
            let Some(loaded) = &state.source else {
                return Ok(None);
            };
            let art = convert(
                &loaded.source,
                width,
                height,
                &mask,
                controls.image_settings.get(),
            )
            .map_err(|error| error.to_string())?;
            Ok(Some(Generated {
                name: tr(language, "Image import"),
                art,
            }))
        }),
        GeneratorTab::Text => {
            let text = controls.text.get();
            let art = render_text(&text, width, height, &mask, controls.text_options.get())
                .map_err(|error| error.to_string())?;
            Ok(Some(Generated {
                name: format!(
                    "{} · {}",
                    tr(language, "Text"),
                    text.chars().take(40).collect::<String>()
                ),
                art,
            }))
        }
        GeneratorTab::Patterns => {
            let pattern = controls.pattern.get();
            let art = render_pattern(
                pattern,
                width,
                height,
                &mask,
                controls.pattern_options.get(),
            )
            .map_err(|error| error.to_string())?;
            Ok(Some(Generated {
                name: tr(language, pattern.name()),
                art,
            }))
        }
    }
}

#[component]
fn Slider(
    label: Signal<String>,
    min: i32,
    max: i32,
    unit: &'static str,
    value: Signal<i32>,
    on_change: Callback<i32>,
    #[prop(optional)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <label class="generator-slider">
            <span><span>{move || label.get()}</span><output>{move || format!("{}{}", value.get(), unit)}</output></span>
            <input type="range" min=min max=max step="1" aria-label=move || label.get()
                prop:value=move || value.get().to_string() disabled=move || disabled.get()
                on:input=move |event| { if let Ok(value) = event_target_value(&event).parse::<i32>() { on_change.run(value); } }/>
        </label>
    }
}

#[component]
fn ForegroundPicker(
    label: Signal<String>,
    level: Signal<Level>,
    on_change: Callback<Level>,
) -> impl IntoView {
    view! {
        <div class="generator-field"><span>{move || label.get()}</span>
            <div class="generator-foreground">
                {Level::ALL.into_iter().filter(|level| *level != Level::Empty).map(|item| view! {
                    <button class="foreground-button" class:chosen=move || level.get() == item aria-label=format!("Foreground level {}", item as u8)
                        aria-pressed=move || (level.get() == item).to_string() on:click=move |_| on_change.run(item)>
                        <i style:background=color(item)></i><span>{item as u8}</span>
                    </button>
                }).collect_view()}
            </div>
        </div>
    }
}

#[component]
fn ImageControls(controls: Controls) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    let settings = controls.image_settings;
    view! {
        <div class="generator-controls-body">
            <label class="image-upload">
                <input type="file" accept=".png,.jpg,.jpeg,.webp,image/png,image/jpeg,image/webp"
                    aria-label=move || tr(language.get(), "Import image file") on:change=move |event| {
                        if let Some(input) = event.target().and_then(|target| target.dyn_into::<HtmlInputElement>().ok()) { controls.load_file(input); }
                    }/>
                {move || controls.image.with(|state| {
                    if let Some(loaded) = &state.source {
                        view! {
                            <div class="image-source" class:panoramic={loaded.source.width() > loaded.source.height().saturating_mul(3)}>
                                <div class="source-thumbnail">
                                    {loaded.preview_url.as_ref().map(|url| view! { <img src=url.clone() alt=move || tr(language.get(), "Imported source image")/> })}
                                </div>
                                <div class="source-info"><strong>{loaded.name.clone()}</strong><span>{format!("{} × {} px", loaded.source.width(), loaded.source.height())}</span><span class="source-link"><T text="Replace image"/></span></div>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="upload-placeholder">
                                <GeneratorIcon tab=GeneratorTab::Image/>
                                <strong><T text="Choose image"/></strong>
                                <span><T text="PNG, JPG or WebP · max 10 MiB"/></span>
                            </div>
                        }.into_any()
                    }
                })}
            </label>
            <div class="image-load-status" role="status">{move || controls.image.with(|state| if state.loading { tr(language.get(), "Decoding image…") } else { state.error.as_ref().map(|error| tr(language.get(), error)).unwrap_or_default() })}</div>
            <div class="generator-section-head"><h3><T text="Conversion"/></h3><button class="button quiet compact" on:click=move |_| settings.set(Settings::default())><T text="Reset"/></button></div>
            <label class="generator-field"><T text="Fit"/>
                <select aria-label=move || tr(language.get(), "Image fit") prop:value=move || match settings.get().fit { Fit::Contain => "contain", Fit::Cover => "cover", Fit::Stretch => "stretch" }
                    on:change=move |event| settings.update(|value| value.fit = match event_target_value(&event).as_str() { "cover" => Fit::Cover, "stretch" => Fit::Stretch, _ => Fit::Contain })>
                    <option value="contain"><T text="Contain · preserve aspect"/></option>
                    <option value="cover"><T text="Cover · crop to fill"/></option>
                    <option value="stretch"><T text="Stretch to calendar"/></option>
                </select>
            </label>
            <Slider label=Signal::derive(move || tr(language.get(), "Scale")) min=25 max=200 unit="%" value=Signal::derive(move || i32::from(settings.get().scale_percent))
                on_change=Callback::new(move |value: i32| settings.update(|s| s.scale_percent = value as u16))/>
            <Slider label=Signal::derive(move || tr(language.get(), "Brightness")) min=-100 max=100 unit="%" value=Signal::derive(move || i32::from(settings.get().brightness))
                on_change=Callback::new(move |value: i32| settings.update(|s| s.brightness = value as i16))/>
            <Slider label=Signal::derive(move || tr(language.get(), "Contrast")) min=-100 max=100 unit="%" value=Signal::derive(move || i32::from(settings.get().contrast))
                on_change=Callback::new(move |value: i32| settings.update(|s| s.contrast = value as i16))/>
            <label class="generator-check"><input type="checkbox" prop:checked=move || settings.get().dark_is_high
                on:change=move |event| settings.update(|s| s.dark_is_high = event_target_checked(&event))/><T text="Dark pixels = higher contributions"/></label>
            <label class="generator-field"><T text="Quantization / dithering"/>
                <select aria-label=move || tr(language.get(), "Image algorithm") prop:value=move || match settings.get().quantization {
                    Quantization::Nearest => "nearest", Quantization::FloydSteinberg => "floyd", Quantization::Ordered => "ordered", Quantization::Threshold => "threshold"
                } on:change=move |event| settings.update(|s| s.quantization = match event_target_value(&event).as_str() {
                    "floyd" => Quantization::FloydSteinberg, "ordered" => Quantization::Ordered, "threshold" => Quantization::Threshold, _ => Quantization::Nearest
                })>
                    <option value="nearest"><T text="Nearest neighbor · five levels"/></option>
                    <option value="floyd">"Floyd–Steinberg"</option>
                    <option value="ordered"><T text="Ordered · Bayer 4×4"/></option>
                    <option value="threshold"><T text="Threshold · two levels"/></option>
                </select>
            </label>
            <Show when=move || matches!(settings.get().quantization, Quantization::FloydSteinberg | Quantization::Ordered)>
                <Slider label=Signal::derive(move || tr(language.get(), "Dither strength")) min=0 max=100 unit="%" value=Signal::derive(move || i32::from(settings.get().dither_strength))
                    on_change=Callback::new(move |value: i32| settings.update(|s| s.dither_strength = value as u8))/>
            </Show>
            <Show when=move || settings.get().quantization == Quantization::Threshold>
                <Slider label=Signal::derive(move || tr(language.get(), "Threshold")) min=0 max=100 unit="%" value=Signal::derive(move || i32::from(settings.get().threshold))
                    on_change=Callback::new(move |value: i32| settings.update(|s| s.threshold = value as u8))/>
            </Show>
            <div class="generator-field">
                <span><T text="Color mapping"/></span>
                <div class="mapping-grid">
                    {(0..5).map(|bin| view! {
                        <label class="mapping-item"><span>{format!("Bin {bin}")}</span><i style:background=move || color(settings.get().mapping[bin])></i>
                            <select aria-label=format!("Map intensity bin {bin}") prop:value=move || (settings.get().mapping[bin] as u8).to_string()
                                on:change=move |event| { if let Some(level) = event_target_value(&event).parse::<u8>().ok().and_then(|level| Level::try_from(level).ok()) { settings.update(|s| s.mapping[bin]=level); } }>
                                {Level::ALL.map(|level| view! { <option value=(level as u8).to_string()>{level as u8}</option> })}
                            </select>
                        </label>
                    }).collect_view()}
                </div>
            </div>
        </div>
    }
}

#[component]
fn TextControls(controls: Controls) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    let options = controls.text_options;
    view! {
        <div class="generator-controls-body">
            <label class="generator-field"><T text="Text"/>
                <input class="generator-text-input" type="text" maxlength="128" aria-label=move || tr(language.get(), "Bitmap text") placeholder=move || tr(language.get(), "Enter text")
                    prop:value=move || controls.text.get() on:input=move |event| controls.text.set(event_target_value(&event))/>
            </label>
            <p class="generator-note"><T text="5 × 7 bitmap · uppercase, lowercase, digits and symbols"/></p>
            <Slider label=Signal::derive(move || tr(language.get(), "Letter spacing")) min=0 max=4 unit=" px" value=Signal::derive(move || options.get().spacing as i32)
                on_change=Callback::new(move |value: i32| options.update(|s| s.spacing=value as usize))/>
            <label class="generator-check"><input type="checkbox" prop:checked=move || options.get().centered
                on:change=move |event| options.update(|s| s.centered=event_target_checked(&event))/><T text="Center in complete weeks"/></label>
            <ForegroundPicker label=Signal::derive(move || tr(language.get(), "Text intensity")) level=Signal::derive(move || options.get().level)
                on_change=Callback::new(move |level: Level| options.update(|s| s.level=level))/>
            <p class="generator-note"><T text="Text never spills into an incomplete week. Reduce letter spacing or shorten the text if needed."/></p>
        </div>
    }
}

#[component]
fn PatternThumbnail(pattern: Pattern) -> impl IntoView {
    let art = render_pattern(pattern, 9, 7, &[true; 63], PatternOptions::default())
        .expect("valid thumbnail canvas");
    let pixels = art.pixels().iter().copied().enumerate().map(|(index, level)| {
        view! { <rect x={index % 9 * 10 + 2} y={index / 9 * 10 + 2} width="8" height="8" rx="1" fill={color(level)}/> }
    }).collect_view();
    view! { <svg viewBox="0 0 92 72" aria-hidden="true">{pixels}</svg> }
}

#[component]
fn PatternControls(controls: Controls) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    let options = controls.pattern_options;
    view! {
        <div class="generator-controls-body">
            <div class="pattern-gallery">
                {Pattern::ALL.into_iter().map(|pattern| view! {
                    <button class="pattern-card" class:chosen=move || controls.pattern.get()==pattern
                        title=move || tr(language.get(), pattern.category()) aria-label=move || format!("{} {}", tr(language.get(), "Template"), tr(language.get(), pattern.name()))
                        aria-pressed=move || (controls.pattern.get()==pattern).to_string()
                        on:click=move |_| controls.pattern.set(pattern)>
                        <PatternThumbnail pattern=pattern/>
                        <span>{move || tr(language.get(), pattern.name())}</span>
                    </button>
                }).collect_view()}
            </div>
            <ForegroundPicker label=Signal::derive(move || tr(language.get(), "Pattern intensity")) level=Signal::derive(move || options.get().level)
                on_change=Callback::new(move |level: Level| options.update(|s| s.level=level))/>
            <label class="generator-check"><input type="checkbox" disabled=move || !controls.pattern.get().repeats()
                prop:checked=move || options.get().repeat on:change=move |event| options.update(|s| s.repeat=event_target_checked(&event))/><T text="Repeat across full weeks"/></label>
            <Slider label=Signal::derive(move || tr(language.get(), "Repeat spacing")) min=0 max=4 unit=" px" value=Signal::derive(move || options.get().spacing as i32)
                disabled=Signal::derive(move || !options.get().repeat || !controls.pattern.get().repeats())
                on_change=Callback::new(move |value: i32| options.update(|s| s.spacing=value as usize))/>
        </div>
    }
}

#[component]
fn GeneratedGrid(id: &'static str, art: PixelArt, calendar: Calendar) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    let width = art.width();
    let height = art.height();
    let cells = art.pixels().iter().copied().enumerate().map(|(index, level)| {
        let valid = calendar.valid(pixel_core::Point { x: index % width, y: index / width });
        view! { <rect x={index % width * 11 + 1} y={index / width * 11 + 1} width="9" height="9" rx="1.5"
            data-generated-level=level as u8 data-generated-valid=valid.to_string()
            class=if valid { "generator-cell" } else { "generator-cell unavailable" }
            fill=if valid { color(level) } else { "transparent" }/> }
    }).collect_view();
    view! { <svg id=id class="generator-grid" viewBox=format!("0 0 {} {}", width*11, height*11)
    role="img" aria-label=move || tr(language.get(), if id=="generated-grid" { "Generated layer preview" } else { "Canvas after applying generated layer" })>{cells}</svg> }
}

#[component]
pub fn GeneratorDialog(studio: Studio, tab: RwSignal<Option<GeneratorTab>>) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    let controls = Controls::new();
    let dialog_ref = NodeRef::<html::Dialog>::new();
    let calendar = Memo::new(move |_| studio.session.with(|session| session.project.calendar()));
    let apply_error = RwSignal::new(String::new());

    Effect::new(move |_| {
        let active = tab.get();
        controls
            .transparent
            .set(active != Some(GeneratorTab::Image));
        apply_error.set(String::new());
        if let Some(dialog) = dialog_ref.get() {
            if active.is_some() && !dialog.open() {
                studio.cancel_gesture();
                if dialog.show_modal().is_err() {
                    tab.set(None);
                }
            } else if active.is_none() && dialog.open() {
                dialog.close();
            }
        }
    });

    let generated = Memo::new(move |_| match tab.get() {
        Some(active) => generate(active, &calendar.get(), controls, language.get()),
        None => Ok(None),
    });
    let composite = Memo::new(move |_| {
        let Some(generated) = generated.get()? else {
            return Ok(None);
        };
        let mut project = studio.session.with(|session| session.project.clone());
        project
            .add_generated(&generated.name, &generated.art, controls.transparent.get())
            .map_err(str::to_owned)?;
        Ok::<_, String>(Some(project.layers.composite()))
    });
    let can_apply =
        move || matches!(generated.get(), Ok(Some(_))) && matches!(composite.get(), Ok(Some(_)));
    let active_label = move || {
        tr(
            language.get(),
            tab.get().unwrap_or(GeneratorTab::Image).title(),
        )
    };

    view! {
        <dialog node_ref=dialog_ref id="generator-dialog" class="generator-dialog" aria-labelledby="generator-title"
            on:cancel=move |event: web_sys::Event| { event.prevent_default(); tab.set(None); }
            on:close=move |_: web_sys::Event| {
                if dialog_ref.get_untracked().is_some_and(|dialog| !dialog.open()) { tab.set(None); }
            }>
            <header class="generator-dialog-header">
                <div><h2 id="generator-title">{active_label}</h2><span><T text="Add generated pixels to your artwork"/></span></div>
                <button class="icon-button" aria-label=move || tr(language.get(), "Close generator") on:click=move |_| tab.set(None)>"×"</button>
            </header>
            <nav class="generator-tabs" aria-label=move || tr(language.get(), "Artwork generators")>
                {GeneratorTab::ALL.into_iter().map(|item| view! {
                    <button class="generator-tab" class:active=move || tab.get()==Some(item) aria-label=move || format!("{} {}", tr(language.get(), "Generator tab"), tr(language.get(), item.label()))
                        aria-pressed=move || (tab.get()==Some(item)).to_string() on:click=move |_| tab.set(Some(item))>
                        <GeneratorIcon tab=item/><span>{move || tr(language.get(), item.label())}</span>
                    </button>
                }).collect_view()}
            </nav>
            <div class="generator-layout">
                <div class="generator-controls">
                    <Show when=move || tab.get()==Some(GeneratorTab::Image)><ImageControls controls=controls/></Show>
                    <Show when=move || tab.get()==Some(GeneratorTab::Text)><TextControls controls=controls/></Show>
                    <Show when=move || tab.get()==Some(GeneratorTab::Patterns)><PatternControls controls=controls/></Show>
                </div>
                <section class="generator-preview-pane">
                    <div class="generator-preview-header"><h3><T text="Preview"/></h3><span class="live-indicator"><i></i><T text="Live"/></span>
                        <span class="generator-dimensions">{move || format!("{} × {} pixels", calendar.get().width(), calendar.get().height())}</span>
                    </div>
                    <div class="generator-preview-panel">
                        <div class="generator-preview-label"><strong><T text="Generated layer"/></strong><span>{move || match generated.get() {
                            Ok(Some(generated)) => format!("{} {}", generated.art.pixels().iter().filter(|&&level| level != Level::Empty).count(), tr(language.get(), "colored days")), _ => tr(language.get(), "Awaiting input")
                        }}</span></div>
                        <div class="generator-artwork">
                            {move || {
                                let calendar = calendar.get();
                                let art = match generated.get() {
                                    Ok(Some(generated)) => generated.art,
                                    _ => PixelArt::new(calendar.width(), calendar.height()).unwrap(),
                                };
                                view! { <GeneratedGrid id="generated-grid" art=art calendar=calendar/> }
                            }}
                        </div>
                    </div>
                    <div class="generator-preview-panel">
                        <div class="generator-preview-label"><strong><T text="Canvas after apply"/></strong><span><T text="New top layer"/></span></div>
                        <div class="generator-artwork composite-artwork">
                            {move || {
                                let calendar = calendar.get();
                                let art = match composite.get() {
                                    Ok(Some(art)) => art,
                                    _ => studio.session.with(|session| session.project.layers.composite()),
                                };
                                view! { <GeneratedGrid id="generator-composite-grid" art=art calendar=calendar/> }
                            }}
                        </div>
                    </div>
                    <label class="generator-check transparent-option">
                        <input type="checkbox" aria-label=move || tr(language.get(), "Transparent empty pixels") prop:checked=move || controls.transparent.get()
                            on:change=move |event| controls.transparent.set(event_target_checked(&event))/>
                        <T text="Transparent empty pixels"/>
                    </label>
                    <p class="generator-note"><T text="Unavailable calendar dates are always skipped. Applying a generator adds one editable layer and is undoable."/></p>
                    <div class="generator-alert" role="status">{move || {
                        let manual = apply_error.get();
                        if !manual.is_empty() { return tr(language.get(), &manual) }
                        match generated.get() {
                            Err(error) => tr(language.get(), &error),
                            Ok(None) => if controls.image.with(|state| state.loading) { tr(language.get(), "Decoding your image…") } else { tr(language.get(), "Choose an image to generate a preview.") },
                            Ok(Some(_)) => composite.get().err().map(|error| tr(language.get(), &error)).unwrap_or_default(),
                        }
                    }}</div>
                </section>
            </div>
            <footer class="generator-dialog-footer">
                <span><T text="Generated artwork stays in this project."/></span>
                <div><button class="button secondary" on:click=move |_| tab.set(None)><T text="Cancel"/></button>
                    <button class="button primary" aria-label=move || tr(language.get(), "Apply generated layer") disabled=move || !can_apply()
                        on:click=move |_| {
                            if let Ok(Some(generated)) = generated.get_untracked() {
                                match studio.apply_generated(&generated.name,&generated.art,controls.transparent.get_untracked()) {
                                    Ok(()) => tab.set(None),
                                    Err(error) => apply_error.set(error.into()),
                                }
                            }
                        }><T text="Add as layer"/></button>
                </div>
            </footer>
        </dialog>
    }
}
