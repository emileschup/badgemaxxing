//! The DOM layer: wires `state` to `index.html`.
//!
//! Everything visible is computed here in the browser: every gallery preview and
//! builder preview is rendered locally into a `data:` image, search runs over the
//! embedded catalog, and links are built locally. The only request this page makes
//! to the badge server is a single reachability check for the "live" indicator.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use badgemaxxing_core::{
    catalog::Catalog,
    levels,
    logo::render_logo,
    logos, render,
    render::{normalize_color, Anim, SWATCHES},
    share::{self, Format},
    uri::build_badge_url,
    BadgeOpts, STYLES,
};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    Document, Element, Event, Headers, HtmlAnchorElement, HtmlDocument, HtmlElement,
    HtmlImageElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement, Request,
    RequestInit, Response,
};

use crate::{
    achievements::{self, Achievement, Achievements},
    readme,
    state::{self, Builder, Gallery},
};

struct App {
    doc: Document,
    /// Base for badge links (the server), ends with `/`.
    api: String,
    catalog: &'static Catalog,
    gallery: Gallery,
    builder: Builder,
    toast_gen: u32,
    achievements: Achievements,
    /// The save as this page last wrote it, to notice edits made while it's open.
    last_saved: Option<String>,
}

type Shared = Rc<RefCell<App>>;

// ---------------------------------------------------------------- small DOM helpers

fn window() -> web_sys::Window {
    web_sys::window().expect_throw("no window")
}

fn by_id(doc: &Document, id: &str) -> Element {
    doc.get_element_by_id(id)
        .unwrap_or_else(|| wasm_bindgen::throw_str(&format!("#{id} is missing from index.html")))
}

fn input(doc: &Document, id: &str) -> HtmlInputElement {
    by_id(doc, id).unchecked_into()
}

fn select(doc: &Document, id: &str) -> HtmlSelectElement {
    by_id(doc, id).unchecked_into()
}

/// Attach a listener that lives as long as the page.
fn on(target: &Element, event: &str, f: impl FnMut(Event) + 'static) {
    let cb = Closure::<dyn FnMut(Event)>::new(f);
    target
        .add_event_listener_with_callback(event, cb.as_ref().unchecked_ref())
        .expect_throw("addEventListener failed");
    cb.forget();
}

fn on_window(event: &str, f: impl FnMut(Event) + 'static) {
    let cb = Closure::<dyn FnMut(Event)>::new(f);
    window()
        .add_event_listener_with_callback(event, cb.as_ref().unchecked_ref())
        .expect_throw("addEventListener failed");
    cb.forget();
}

fn after(ms: i32, f: impl FnOnce() + 'static) {
    let cb = Closure::once_into_js(f);
    let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms);
}

/// Log instead of losing errors from event handlers.
fn report(r: Result<(), JsValue>) {
    if let Err(e) = r {
        web_sys::console::error_1(&e);
    }
}

/// The element matching `selector` that an event happened on (or inside).
fn closest(e: &Event, selector: &str) -> Option<Element> {
    e.target()?
        .dyn_into::<Element>()
        .ok()?
        .closest(selector)
        .ok()?
}

fn svg_data_url(svg: &str) -> String {
    format!(
        "data:image/svg+xml;charset=utf-8,{}",
        js_sys::encode_uri_component(svg)
    )
}

/// A badge rendered locally. Using an `<img>` (not inline SVG) keeps each badge's
/// internal ids isolated from the rest of the page.
fn badge_img(doc: &Document, svg: &str, alt: &str) -> Result<web_sys::Node, JsValue> {
    let img = doc.create_element("img")?;
    img.set_attribute("src", &svg_data_url(svg))?;
    img.set_attribute("alt", alt)?;
    Ok(img.into())
}

fn set_text(doc: &Document, id: &str, text: &str) {
    by_id(doc, id).set_text_content(Some(text));
}

// ---------------------------------------------------------------- feedback

fn toast(app: &Shared, msg: &str) {
    let (doc, generation) = {
        let mut a = app.borrow_mut();
        a.toast_gen += 1;
        (a.doc.clone(), a.toast_gen)
    };
    let el = by_id(&doc, "toast");
    el.set_text_content(Some(msg));
    let _ = el.class_list().add_1("show");
    let app = app.clone();
    after(1800, move || {
        // a newer toast keeps showing
        if app.borrow().toast_gen == generation {
            let _ = el.class_list().remove_1("show");
        }
    });
}

async fn clipboard_write(text: &str) -> bool {
    let nav = window().navigator();
    // navigator.clipboard is undefined on plain http (except localhost)
    let available = js_sys::Reflect::get(&nav, &"clipboard".into())
        .map(|v| !v.is_undefined())
        .unwrap_or(false);
    available
        && JsFuture::from(nav.clipboard().write_text(text))
            .await
            .is_ok()
}

fn fallback_copy(doc: &Document, text: &str) -> bool {
    let (Ok(el), Some(body)) = (doc.create_element("textarea"), doc.body()) else {
        return false;
    };
    let ta: HtmlTextAreaElement = el.unchecked_into();
    ta.set_value(text);
    let _ = ta.style().set_property("position", "fixed");
    let _ = ta.style().set_property("opacity", "0");
    if body.append_child(&ta).is_err() {
        return false;
    }
    ta.select();
    let ok = doc
        .unchecked_ref::<HtmlDocument>()
        .exec_command("copy")
        .unwrap_or(false);
    ta.remove();
    ok
}

/// What every copy says when it worked: short, the text is what matters.
const COPIED: &str = "Copied";

fn copy(app: &Shared, text: String, done: String) {
    copy_and_award(app, text, done, None);
}

/// Copy, and when it worked also unlock `also` (on top of "First copy").
fn copy_and_award(app: &Shared, text: String, done: String, also: Option<&'static str>) {
    let app = app.clone();
    spawn_local(async move {
        let doc = app.borrow().doc.clone();
        let ok = clipboard_write(&text).await || fallback_copy(&doc, &text);
        toast(
            &app,
            if ok {
                &done
            } else {
                "Couldn't copy here. Select the text and copy it yourself."
            },
        );
        if ok {
            award(&app, "copy");
            if let Some(id) = also {
                award(&app, id);
            }
        }
    });
}

fn download(doc: &Document, name: &str, svg: &str) -> Result<(), JsValue> {
    let parts = js_sys::Array::of1(&JsValue::from_str(svg));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("image/svg+xml");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    let a: HtmlAnchorElement = doc.create_element("a")?.unchecked_into();
    a.set_href(&url);
    a.set_download(name);
    doc.body().ok_or("no body")?.append_child(&a)?;
    a.click();
    a.remove();
    after(1000, move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    Ok(())
}

// ---------------------------------------------------------------- boot

pub fn start() -> Result<(), JsValue> {
    let doc = window().document().ok_or("no document")?;
    let href = window().location().href()?;
    let page_base = web_sys::Url::new_with_base("./", &href)?.href();
    // <meta name="badgemaxxing-api" content="https://..."> when the server lives elsewhere
    let api = doc
        .query_selector("meta[name=badgemaxxing-api]")?
        .and_then(|m| m.get_attribute("content"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(|s| if s.ends_with('/') { s } else { format!("{s}/") })
        .unwrap_or(page_base);

    let app: Shared = Rc::new(RefCell::new(App {
        doc: doc.clone(),
        api,
        catalog: Catalog::get(),
        gallery: Gallery::default(),
        builder: Builder::default(),
        toast_gen: 0,
        achievements: Achievements::default(),
        last_saved: None,
    }));

    init_page(&app)?;
    init_gallery(&app)?;
    init_builder(&app)?;
    init_emoji(&app)?;
    init_check(&app)?;
    init_achievements(&app)?;
    probe_server(&app)?;
    doc.document_element()
        .ok_or("no <html>")?
        .class_list()
        .add_1("ready")?;
    Ok(())
}

fn init_page(app: &Shared) -> Result<(), JsValue> {
    let a = app.borrow();
    let doc = &a.doc;

    set_text(doc, "count", &a.catalog.badges.len().to_string());

    // the title: the badgemaxxing logo, with the effect only /badgemaxxing.svg has
    by_id(doc, "logo").append_child(&badge_img(doc, &render_logo(Some(400)), "badgemaxxing")?)?;

    // the hero: real links, each next to the badge it draws
    let examples = by_id(doc, "hero-examples");
    for o in state::hero_examples() {
        let url = build_badge_url("/", &o);
        let li = doc.create_element("li")?;
        let code = doc.create_element("code")?;
        // the part that describes the badge stands out from the plumbing around it
        let (path, query) = url
            .split_once('?')
            .map_or((url.as_str(), ""), |(p, q)| (p, q));
        let (prefix, name) = path.rsplit_once('/').unwrap_or(("", path));
        code.append_with_str_1(&format!("{prefix}/"))?;
        let b = doc.create_element("b")?;
        b.set_text_content(Some(name));
        code.append_child(&b)?;
        if !query.is_empty() {
            code.append_with_str_1(&format!("?{query}"))?;
        }
        code.set_attribute("title", &url)?;
        li.append_child(&code)?;
        let alt = share::alt_text(
            o.label.as_deref().unwrap_or(""),
            o.message.as_deref().unwrap_or(""),
        );
        li.append_child(&badge_img(doc, &render(&o), &alt)?)?;
        examples.append_child(&li)?;
    }

    for id in ["style", "b-style"] {
        let sel = by_id(doc, id);
        for style in STYLES {
            let o = doc.create_element("option")?;
            o.set_attribute("value", style)?;
            o.set_text_content(Some(style));
            sel.append_child(&o)?;
        }
    }

    for (id, choices) in [
        ("b-size", &state::SIZES[..]),
        ("b-speed", &state::SPEEDS[..]),
    ] {
        let sel = by_id(doc, id);
        for (value, text) in choices.iter() {
            let o = doc.create_element("option")?;
            o.set_attribute("value", value)?;
            o.set_text_content(Some(text));
            sel.append_child(&o)?;
        }
    }

    // grouped under headings, so the long list stays easy to scan
    let anims = by_id(doc, "b-anims");
    let jump = by_id(doc, "anim-jump");
    for group in Anim::GROUPS {
        let b = doc.create_element("button")?;
        b.set_attribute("type", "button")?;
        b.set_attribute("class", "chip")?;
        b.set_attribute("id", &format!("jump-{}", group_id(group)))?;
        b.set_attribute("data-group", &group_id(group))?;
        b.set_text_content(Some(group));
        jump.append_child(&b)?;

        let heading = doc.create_element("p")?;
        heading.set_attribute("class", "anim-group")?;
        heading.set_attribute("id", &format!("group-{}", group_id(group)))?;
        heading.set_text_content(Some(group));
        anims.append_child(&heading)?;
        for a in Anim::ALL.into_iter().filter(|a| a.group() == group) {
            append_anim_choice(doc, &anims, a)?;
        }
    }

    // logo suggestions for the builder's Logo field
    let list = by_id(doc, "logo-list");
    for l in logos::all() {
        let o = doc.create_element("option")?;
        o.set_attribute("value", l.name)?;
        o.set_text_content(Some(l.title));
        list.append_child(&o)?;
    }

    let swatches = by_id(doc, "swatches");
    for name in SWATCHES {
        let b = doc.create_element("button")?;
        b.set_attribute("type", "button")?;
        b.set_attribute("title", name)?;
        b.set_attribute("aria-label", &format!("Use {name}"))?;
        b.set_attribute("data-color", name)?;
        b.unchecked_ref::<HtmlElement>()
            .style()
            .set_property("background", &normalize_color(Some(name), "#000000"))?;
        swatches.append_child(&b)?;
    }

    set_text(doc, "doc-live", &state::doc_live(&a.api));
    set_text(doc, "doc-query", &state::doc_query(&a.api));
    set_text(doc, "doc-curl", &state::doc_curl(&a.api));
    Ok(())
}

/// One animation choice in the builder: a checkbox and a badge with the
/// animation's name, doing that animation.
fn append_anim_choice(doc: &Document, anims: &Element, a: Anim) -> Result<(), JsValue> {
    let label = doc.create_element("label")?;
    label.set_attribute("class", "anim")?;
    label.set_attribute("id", &format!("choice-{}", a.name()))?;
    label.set_attribute("title", a.describe())?;
    let cb = doc.create_element("input")?;
    cb.set_attribute("type", "checkbox")?;
    cb.set_attribute("id", &format!("anim-{}", a.name()))?;
    cb.set_attribute("data-anim", a.name())?;
    let what = doc.create_element("small")?;
    what.set_text_content(Some(a.describe()));
    label.append_child(&cb)?;
    label.append_child(&badge_img(doc, &render(&state::anim_preview(a)), a.name())?)?;
    label.append_child(&what)?;
    anims.append_child(&label)?;
    Ok(())
}

/// Show only the animations (and group headings) matching the search box.
fn filter_anims(doc: &Document, query: &str) {
    let mut shown_any = false;
    for group in Anim::GROUPS {
        let mut shown = 0;
        for a in Anim::ALL.into_iter().filter(|a| a.group() == group) {
            let visible = state::anim_matches(a, query);
            if let Some(el) = doc.get_element_by_id(&format!("choice-{}", a.name())) {
                el.unchecked_into::<HtmlElement>().set_hidden(!visible);
            }
            shown += usize::from(visible);
        }
        for prefix in ["group", "jump"] {
            if let Some(el) = doc.get_element_by_id(&format!("{prefix}-{}", group_id(group))) {
                el.unchecked_into::<HtmlElement>().set_hidden(shown == 0);
            }
        }
        shown_any |= shown > 0;
    }
    if let Some(el) = doc.get_element_by_id("anim-none") {
        el.unchecked_into::<HtmlElement>().set_hidden(shown_any);
    }
}

fn group_id(group: &str) -> String {
    group.to_lowercase().replace(' ', "-")
}

/// One request to the badge server, so the builder can say whether its links will work.
fn probe_server(app: &Shared) -> Result<(), JsValue> {
    let a = app.borrow();
    let status = by_id(&a.doc, "live-status");
    let img = HtmlImageElement::new()?;
    let ok = {
        let s = status.clone();
        Closure::once_into_js(move || {
            s.set_text_content(Some("● live"));
            s.set_class_name("ok");
        })
    };
    let err = Closure::once_into_js(move || {
        status.set_text_content(Some(
            "● badge server not reachable from here, so these links won't load yet",
        ));
        status.set_class_name("warn");
    });
    img.set_onload(Some(ok.unchecked_ref()));
    img.set_onerror(Some(err.unchecked_ref()));
    img.set_src(&format!("{}badge/ok-ok-brightgreen.svg", a.api));
    Ok(())
}

// ---------------------------------------------------------------- gallery

fn init_gallery(app: &Shared) -> Result<(), JsValue> {
    let doc = app.borrow().doc.clone();

    let search = input(&doc, "search");
    {
        let app = app.clone();
        let el = search.clone();
        on(&search, "input", move |_| {
            app.borrow_mut().gallery.set_query(el.value());
            report(render_grid(&app));
        });
    }

    let style = select(&doc, "style");
    style.set_value("flat");
    {
        let app = app.clone();
        let el = style.clone();
        on(&style, "change", move |_| {
            app.borrow_mut().gallery.style = el.value();
            report(render_grid(&app));
        });
    }

    let format = select(&doc, "format");
    {
        let app = app.clone();
        let el = format.clone();
        on(&format, "change", move |_| {
            app.borrow_mut().gallery.format = Format::from_value(&el.value());
        });
    }

    {
        let app = app.clone();
        on(&by_id(&doc, "chips"), "click", move |e| {
            let Some(chip) = closest(&e, ".chip") else {
                return;
            };
            let cat = chip.get_attribute("data-cat").unwrap_or_default();
            app.borrow_mut()
                .gallery
                .select_category((!cat.is_empty()).then_some(cat));
            report(render_chips(&app));
            report(render_grid(&app));
        });
    }

    for container in ["grid", "check-suggest"] {
        let app = app.clone();
        on(&by_id(&doc, container), "click", move |e| {
            let Some(card) = closest(&e, ".card") else {
                return;
            };
            let Some(i) = card
                .get_attribute("data-index")
                .and_then(|v| v.parse::<usize>().ok())
            else {
                return;
            };
            let (text, loaded, doc, tasteful) = {
                let a = app.borrow();
                let Some(badge) = a.catalog.badges.get(i) else {
                    return;
                };
                (
                    a.gallery.snippet(badge, &a.api),
                    // a unique badge is drawn by hand: there's nothing to edit
                    badge
                        .unique
                        .is_empty()
                        .then(|| a.builder.load(badge, &a.gallery.style)),
                    a.doc.clone(),
                    badge.category == "maxxing",
                )
            };
            // a badge from the Maxxing family shows taste
            copy_and_award(&app, text, COPIED.into(), tasteful.then_some("taste"));
            // it also goes into the editor, to tweak from there
            if let Some(loaded) = loaded {
                fill_form(&doc, &loaded);
                read_builder(&app);
                by_id(&doc, "builder").scroll_into_view();
            }
            let _ = card.class_list().add_1("copied");
            after(900, move || {
                let _ = card.class_list().remove_1("copied");
            });
        });
    }

    {
        let app = app.clone();
        on(&by_id(&doc, "more"), "click", move |_| {
            app.borrow_mut().gallery.show_more();
            report(render_grid(&app));
        });
    }

    render_chips(app)?;
    render_grid(app)
}

/// The gallery's own family, shown as a badge among the category chips.
const MAXXING: &str = "maxxing";

fn render_chips(app: &Shared) -> Result<(), JsValue> {
    let a = app.borrow();
    let doc = &a.doc;
    let chips = by_id(doc, "chips");
    chips.set_inner_html("");
    let current = a.gallery.category.as_deref().unwrap_or("");
    let make = |id: &str, title: &str, n: usize| -> Result<(), JsValue> {
        let c = doc.create_element("button")?;
        c.set_attribute("type", "button")?;
        c.set_attribute("class", "chip")?;
        c.set_attribute("role", "tab")?;
        c.set_attribute(
            "aria-selected",
            if current == id { "true" } else { "false" },
        )?;
        c.set_attribute("data-cat", id)?;
        if id == MAXXING {
            // the house family gets to be a badge itself
            c.set_attribute("class", "chip chip-badge")?;
            c.set_attribute("aria-label", &format!("{title} · {n}"))?;
            let svg = render(&BadgeOpts {
                label: Some("maxxing".into()),
                message: Some(n.to_string()),
                color: Some("#ec4899".into()),
                size: Some(120),
                ..Default::default()
            });
            c.append_child(&badge_img(doc, &svg, "")?)?;
        } else {
            c.set_text_content(Some(&format!("{title} · {n}")));
        }
        chips.append_child(&c)?;
        Ok(())
    };
    make("", "All", a.catalog.badges.len())?;
    // Maxxing first, then the rest in catalog order
    let cats = a.catalog.categories.iter();
    for cat in cats
        .clone()
        .filter(|c| c.id == MAXXING)
        .chain(cats.filter(|c| c.id != MAXXING))
    {
        let n = a.catalog.count_in(&cat.id);
        if n > 0 {
            make(&cat.id, &cat.title, n)?;
        }
    }
    Ok(())
}

/// A clickable catalog badge (gallery and README suggestions): copies it and opens it in the editor.
fn badge_card(a: &App, i: usize) -> Result<Element, JsValue> {
    let doc = &a.doc;
    let b = &a.catalog.badges[i];
    let card = doc.create_element("button")?;
    card.set_attribute("type", "button")?;
    card.set_attribute("class", "card")?;
    card.set_attribute("data-index", &i.to_string())?;
    let svg = if b.unique.is_empty() {
        card.set_attribute("title", "Click to copy")?;
        render(&b.opts(&a.gallery.style))
    } else {
        card.set_attribute("class", "card unique")?;
        card.set_attribute(
            "title",
            "Click to copy. Unique badges are drawn by hand, so they can't be edited",
        )?;
        badgemaxxing_core::unique::render(&b.unique, None).unwrap_or_default()
    };
    card.append_child(&badge_img(doc, &svg, &b.alt())?)?;
    let small = doc.create_element("small")?;
    let caption = if !b.unique.is_empty() {
        "Unique · not editable".to_string()
    } else if b.author.is_empty() {
        a.catalog
            .categories
            .iter()
            .find(|c| c.id == b.category)
            .map(|c| c.title.clone())
            .unwrap_or_default()
    } else {
        format!("by {}", b.author)
    };
    small.set_text_content(Some(&caption));
    card.append_child(&small)?;
    Ok(card)
}

fn render_grid(app: &Shared) -> Result<(), JsValue> {
    let a = app.borrow();
    let doc = &a.doc;
    let grid = by_id(doc, "grid");
    grid.set_inner_html("");

    let matches = a.gallery.matches(a.catalog);
    if matches.is_empty() {
        let p = doc.create_element("p")?;
        p.set_attribute("class", "empty")?;
        p.set_text_content(Some("No badges match. Make your own above."));
        grid.append_child(&p)?;
    }

    let frag = doc.create_document_fragment();
    for &i in a.gallery.page(&matches) {
        frag.append_child(badge_card(&a, i)?.as_ref())?;
    }
    grid.append_child(&frag)?;

    set_text(
        doc,
        "result-count",
        &state::result_count_text(matches.len()),
    );
    let more = by_id(doc, "more");
    if a.gallery.has_more(matches.len()) {
        more.remove_attribute("hidden")?;
    } else {
        more.set_attribute("hidden", "")?;
    }
    Ok(())
}

// ---------------------------------------------------------------- builder

// ---------------------------------------------------------------- emoji picker

/// The panel's grid: a tab's emoji, or what a search found. Tab 0 is the animated
/// emoji; the others are `emoji::TABS`, one along.
fn render_emoji(doc: &Document, tab: usize, query: &str) -> Result<(), JsValue> {
    let tabs = by_id(doc, "emoji-tabs");
    tabs.set_inner_html("");
    let titles = std::iter::once(crate::emoji::ANIMATED_TAB)
        .chain(crate::emoji::TABS.iter().map(|(title, _)| *title));
    for (i, title) in titles.enumerate() {
        let b = doc.create_element("button")?;
        b.set_attribute("type", "button")?;
        b.set_attribute("role", "tab")?;
        b.set_attribute("data-tab", &i.to_string())?;
        let on = query.trim().is_empty() && i == tab;
        b.set_attribute("aria-selected", if on { "true" } else { "false" })?;
        b.set_text_content(Some(title));
        tabs.append_child(&b)?;
    }
    let searching = !query.trim().is_empty();
    let grid = by_id(doc, "emoji-grid");
    grid.set_inner_html("");
    // the animated ones: on their tab, or first among search results
    let on = checked_animations(doc);
    let moving: Vec<Anim> = if searching {
        crate::emoji::search_animated(query)
    } else if tab == 0 {
        crate::emoji::ANIMATED.iter().map(|(_, a, _)| *a).collect()
    } else {
        Vec::new()
    };
    if tab == 0 && !searching {
        let note = doc.create_element("p")?;
        note.set_attribute("class", "emoji-note")?;
        note.set_text_content(Some("These move on the badge."));
        grid.append_child(&note)?;
    }
    for a in &moving {
        let Some((e, _, _)) = crate::emoji::ANIMATED.iter().find(|(_, x, _)| x == a) else {
            continue;
        };
        let b = doc.create_element("button")?;
        b.set_attribute("type", "button")?;
        b.set_attribute("class", "live")?;
        b.set_attribute("data-emoji-anim", a.name())?;
        b.set_attribute("title", &format!("{} (animated)", a.describe()))?;
        b.set_attribute("aria-label", &format!("{} (animated)", a.describe()))?;
        b.set_attribute(
            "aria-pressed",
            if on.contains(a) { "true" } else { "false" },
        )?;
        b.set_text_content(Some(e));
        grid.append_child(&b)?;
    }
    let found: Vec<(&str, &str)> = if !searching {
        if tab == 0 {
            Vec::new()
        } else {
            crate::emoji::TABS[tab - 1].1.to_vec()
        }
    } else {
        let all: Vec<(&str, &str)> = crate::emoji::TABS
            .iter()
            .flat_map(|(_, set)| set.iter().copied())
            .collect();
        crate::emoji::search(query)
            .into_iter()
            .filter_map(|e| all.iter().find(|(x, _)| *x == e).copied())
            .collect()
    };
    if found.is_empty() && moving.is_empty() {
        let p = doc.create_element("p")?;
        p.set_attribute("class", "empty")?;
        p.set_text_content(Some("Nothing here. Try your system's emoji picker."));
        grid.append_child(&p)?;
    }
    for (e, names) in found {
        let b = doc.create_element("button")?;
        b.set_attribute("type", "button")?;
        b.set_attribute("data-emoji", e)?;
        // the first word names it, for screen readers and on hover
        let name = names.split(' ').next().unwrap_or(e);
        b.set_attribute("title", name)?;
        b.set_attribute("aria-label", name)?;
        b.set_text_content(Some(e));
        grid.append_child(&b)?;
    }
    Ok(())
}

fn set_emoji_panel(doc: &Document, open: bool) {
    by_id(doc, "emoji-panel")
        .unchecked_into::<HtmlElement>()
        .set_hidden(!open);
    let _ = by_id(doc, "emoji-open")
        .set_attribute("aria-expanded", if open { "true" } else { "false" });
}

fn init_emoji(app: &Shared) -> Result<(), JsValue> {
    let doc = app.borrow().doc.clone();
    let tab = Rc::new(Cell::new(0usize));
    render_emoji(&doc, 0, "")?;
    {
        let (doc2, tab) = (doc.clone(), tab.clone());
        on(&by_id(&doc, "emoji-open"), "click", move |_| {
            let open = by_id(&doc2, "emoji-panel")
                .unchecked_into::<HtmlElement>()
                .hidden();
            set_emoji_panel(&doc2, open);
            if open {
                // fresh each time, so the animated emoji show what's ticked now
                let q = input(&doc2, "emoji-search").value();
                report(render_emoji(&doc2, tab.get(), &q));
                // on phones the keyboard would cover the sheet, so search waits for a tap there
                let wide = window()
                    .inner_width()
                    .ok()
                    .and_then(|w| w.as_f64())
                    .is_some_and(|w| w > 560.0);
                if wide {
                    let _ = input(&doc2, "emoji-search").focus();
                }
            }
        });
    }
    {
        let (doc2, tab) = (doc.clone(), tab.clone());
        on(&by_id(&doc, "emoji-tabs"), "click", move |e| {
            let Some(i) = closest(&e, "[data-tab]")
                .and_then(|b| b.get_attribute("data-tab"))
                .and_then(|v| v.parse::<usize>().ok())
            else {
                return;
            };
            tab.set(i);
            input(&doc2, "emoji-search").set_value("");
            report(render_emoji(&doc2, i, ""));
        });
    }
    {
        let (doc2, tab) = (doc.clone(), tab.clone());
        on(&by_id(&doc, "emoji-search"), "input", move |_| {
            let q = input(&doc2, "emoji-search").value();
            report(render_emoji(&doc2, tab.get(), &q));
        });
    }
    // picking one (or none) fills the field, like typing it would
    // an animated one ticks its animation instead, and replaces whatever emoji was there
    let pick = {
        let app = app.clone();
        move |value: &str, moving: Option<&str>| {
            let doc = app.borrow().doc.clone();
            for (_, a, _) in crate::emoji::ANIMATED {
                if let Some(cb) = doc.get_element_by_id(&format!("anim-{}", a.name())) {
                    cb.unchecked_into::<HtmlInputElement>()
                        .set_checked(moving == Some(a.name()));
                }
            }
            input(&doc, "b-emoji").set_value(value);
            read_builder(&app);
            set_emoji_panel(&doc, false);
            let _ = by_id(&doc, "emoji-open")
                .unchecked_into::<HtmlElement>()
                .focus();
        }
    };
    {
        let pick = pick.clone();
        on(&by_id(&doc, "emoji-grid"), "click", move |e| {
            if let Some(v) = closest(&e, "[data-emoji]").and_then(|b| b.get_attribute("data-emoji"))
            {
                pick(&v, None);
            } else if let Some(a) =
                closest(&e, "[data-emoji-anim]").and_then(|b| b.get_attribute("data-emoji-anim"))
            {
                pick("", Some(&a));
            }
        });
    }
    on(&by_id(&doc, "emoji-clear"), "click", move |_| {
        pick("", None)
    });
    // a click anywhere else, or Escape, closes it
    {
        let doc2 = doc.clone();
        on(
            &doc.document_element().ok_or("no <html>")?,
            "click",
            move |e| {
                // a tab redraws the panel as it's clicked, so its button may be gone from
                // the page by now: that click came from inside, so it doesn't count
                let gone = e
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                    .is_some_and(|n| !n.is_connected());
                if !gone && closest(&e, ".emoji-cell").is_none() {
                    set_emoji_panel(&doc2, false);
                }
            },
        );
    }
    {
        let doc2 = doc.clone();
        on(
            &doc.document_element().ok_or("no <html>")?,
            "keydown",
            move |e| {
                let open = !by_id(&doc2, "emoji-panel")
                    .unchecked_into::<HtmlElement>()
                    .hidden();
                if open && e.unchecked_ref::<web_sys::KeyboardEvent>().key() == "Escape" {
                    set_emoji_panel(&doc2, false);
                    let _ = by_id(&doc2, "emoji-open")
                        .unchecked_into::<HtmlElement>()
                        .focus();
                }
            },
        );
    }
    Ok(())
}

/// What a builder button copies: `(text, confirmation)`, or a message saying why it can't.
type CopyAction = fn(&App) -> Result<(String, String), String>;

const TEXT_FIELDS: [&str; 6] = [
    "b-label",
    "b-message",
    "b-emoji",
    "b-color",
    "b-lcolor",
    "b-logo",
];

fn init_builder(app: &Shared) -> Result<(), JsValue> {
    let doc = app.borrow().doc.clone();

    // the form starts from the builder's defaults (one source of truth)
    fill_form(&doc, &app.borrow().builder);
    select(&doc, "b-size").set_value("");
    select(&doc, "b-speed").set_value("");

    for id in TEXT_FIELDS {
        let app = app.clone();
        on(&by_id(&doc, id), "input", move |_| read_builder(&app));
    }
    {
        let app = app.clone();
        on(&by_id(&doc, "b-anims"), "change", move |_| {
            read_builder(&app)
        });
    }
    for id in ["b-style", "b-size", "b-speed", "b-compact", "b-mono"] {
        let app = app.clone();
        on(&by_id(&doc, id), "change", move |_| read_builder(&app));
    }
    for (pick, text) in [("b-color-pick", "b-color"), ("b-lcolor-pick", "b-lcolor")] {
        let app = app.clone();
        let doc2 = doc.clone();
        on(&by_id(&doc, pick), "input", move |_| {
            input(&doc2, text).set_value(&input(&doc2, pick).value());
            read_builder(&app);
        });
    }
    {
        let app = app.clone();
        let doc2 = doc.clone();
        on(&by_id(&doc, "swatches"), "click", move |e| {
            let Some(name) =
                closest(&e, "[data-color]").and_then(|b| b.get_attribute("data-color"))
            else {
                return;
            };
            input(&doc2, "b-color").set_value(&name);
            read_builder(&app);
        });
    }
    {
        // the logo copies the badgemaxxing badge, linking back to the site
        let app = app.clone();
        on(&by_id(&doc, "logo"), "click", move |_| {
            award(&app, "trick");
            let text = state::logo_snippet(&app.borrow().api);
            copy(&app, text, COPIED.into());
        });
    }
    on(&by_id(&doc, "builder-form"), "submit", |e| {
        e.prevent_default()
    });
    {
        let url = input(&doc, "b-url");
        let el = url.clone();
        on(&url, "focus", move |_| el.select());
    }
    {
        let doc2 = doc.clone();
        on(&by_id(&doc, "b-anim-search"), "input", move |_| {
            filter_anims(&doc2, &input(&doc2, "b-anim-search").value());
        });
    }
    {
        // jump buttons scroll the animation window (not the page) to a group
        let doc2 = doc.clone();
        on(&by_id(&doc, "anim-jump"), "click", move |e| {
            let Some(id) = closest(&e, "[data-group]").and_then(|b| b.get_attribute("data-group"))
            else {
                return;
            };
            if let Some(heading) = doc2.get_element_by_id(&format!("group-{id}")) {
                let top = heading.unchecked_into::<HtmlElement>().offset_top();
                by_id(&doc2, "anim-scroll").set_scroll_top(top);
            }
        });
    }
    {
        // a chip in "Selected" removes that animation
        let app = app.clone();
        let doc2 = doc.clone();
        on(&by_id(&doc, "anim-picked"), "click", move |e| {
            let Some(name) = closest(&e, "[data-anim]").and_then(|b| b.get_attribute("data-anim"))
            else {
                return;
            };
            input(&doc2, &format!("anim-{name}")).set_checked(false);
            read_builder(&app);
        });
    }

    // what each button copies (computed from the current builder state)
    let buttons: [(&str, CopyAction); 5] = [
        ("copy-md", |a| Ok((a.builder.readme(&a.api), COPIED.into()))),
        ("copy-url", |a| Ok((a.builder.url(&a.api), COPIED.into()))),
        ("copy-html", |a| {
            let s = share::snippet(Format::Html, &a.builder.url(&a.api), &a.builder.alt());
            Ok((s, COPIED.into()))
        }),
        ("copy-svg", |a| Ok((a.builder.svg(), COPIED.into()))),
        ("copy-row", |a| {
            let row = a.builder.catalog_row("your-github-handle")?;
            Ok((row, COPIED.into()))
        }),
    ];
    for (id, make) in buttons {
        let app = app.clone();
        on(&by_id(&doc, id), "click", move |_| {
            let result = make(&app.borrow());
            match result {
                Ok((text, done)) => copy(&app, text, done),
                Err(msg) => toast(&app, &msg),
            }
        });
    }
    {
        let app = app.clone();
        on(&by_id(&doc, "dl"), "click", move |_| {
            let (doc, name, svg) = {
                let a = app.borrow();
                (a.doc.clone(), a.builder.download_name(), a.builder.svg())
            };
            match download(&doc, &name, &svg) {
                Ok(()) => toast(&app, &format!("Downloaded {name}")),
                Err(e) => report(Err(e)),
            }
        });
    }

    {
        // the bottom bar on narrow screens: follows scrolling and resizing, copies like the main button
        let doc2 = doc.clone();
        on_window("scroll", move |_| sync_mini_preview(&doc2));
        let doc2 = doc.clone();
        on_window("resize", move |_| sync_mini_preview(&doc2));
        let app = app.clone();
        on(&by_id(&doc, "mini-copy"), "click", move |_| {
            let text = {
                let a = app.borrow();
                a.builder.readme(&a.api)
            };
            copy(&app, text, COPIED.into());
        });
    }
    sync_pickers(&doc, &app.borrow().builder);
    update_preview(app)?;
    sync_mini_preview(&doc);
    Ok(())
}

/// Put a builder's text, colors, style, emoji, logo and mono switch into the form.
/// (Animations, size and speed are left as the form has them.)
fn fill_form(doc: &Document, b: &Builder) {
    input(doc, "b-label").set_value(&b.label);
    input(doc, "b-message").set_value(&b.message);
    input(doc, "b-color").set_value(&b.color);
    input(doc, "b-lcolor").set_value(&b.label_color);
    input(doc, "b-emoji").set_value(&b.emoji);
    input(doc, "b-logo").set_value(&b.logo);
    input(doc, "b-mono").set_checked(b.mono);
    select(doc, "b-style").set_value(&b.style);
}

fn sync_pickers(doc: &Document, b: &Builder) {
    if let Some(hex) = state::picker_hex(&b.color) {
        input(doc, "b-color-pick").set_value(&hex);
    }
    if let Some(hex) = state::picker_hex(&b.label_color) {
        input(doc, "b-lcolor-pick").set_value(&hex);
    }
}

/// The animations ticked in the builder, in canonical order.
fn checked_animations(doc: &Document) -> Vec<Anim> {
    Anim::ALL
        .into_iter()
        .filter(|a| {
            doc.get_element_by_id(&format!("anim-{}", a.name()))
                .map(|el| el.unchecked_into::<HtmlInputElement>().checked())
                .unwrap_or(false)
        })
        .collect()
}

fn read_builder(app: &Shared) {
    let doc = app.borrow().doc.clone();
    let b = Builder {
        label: input(&doc, "b-label").value(),
        message: input(&doc, "b-message").value(),
        color: input(&doc, "b-color").value(),
        label_color: input(&doc, "b-lcolor").value(),
        style: select(&doc, "b-style").value(),
        emoji: input(&doc, "b-emoji").value(),
        animations: checked_animations(&doc),
        size: state::parse_size(&select(&doc, "b-size").value()),
        speed: state::parse_speed(&select(&doc, "b-speed").value()),
        compact: input(&doc, "b-compact").checked(),
        mono: input(&doc, "b-mono").checked(),
        logo: input(&doc, "b-logo").value(),
    };
    sync_pickers(&doc, &b);
    let _ = by_id(&doc, "builder-form")
        .class_list()
        .toggle_with_force("mono", b.mono);
    let (stacked, branded) = (b.animations.len() >= 5, logos::find(&b.logo).is_some());
    app.borrow_mut().builder = b;
    report(update_preview(app));
    if stacked {
        award(app, "stack");
    }
    if branded {
        award(app, "logo");
    }
}

fn update_preview(app: &Shared) -> Result<(), JsValue> {
    let a = app.borrow();
    let svg = a.builder.svg();
    let alt = a.builder.alt();
    for id in ["stage-dark", "stage-light"] {
        let stage = by_id(&a.doc, id);
        // a chosen size is shown as it really is, not zoomed like the normal preview
        stage
            .class_list()
            .toggle_with_force("sized", a.builder.size.is_some())?;
        stage.set_inner_html("");
        stage.append_child(&badge_img(&a.doc, &svg, &alt)?)?;
    }
    input(&a.doc, "b-url").set_value(&a.builder.readme(&a.api));
    // the bar at the bottom of narrow screens shows the same badge
    let mini = by_id(&a.doc, "mini-stage");
    mini.set_inner_html("");
    mini.append_child(&badge_img(&a.doc, &svg, &alt)?)?;
    show_picked(&a.doc, &a.builder.animations)
}

/// On narrow screens the preview sits below the form, out of sight while you edit.
/// While the builder is on screen but its preview isn't, a bar at the bottom of the
/// screen shows the badge. (Wide screens hide the bar in CSS: the preview stays in view.)
fn sync_mini_preview(doc: &Document) {
    let vh = window()
        .inner_height()
        .ok()
        .and_then(|h| h.as_f64())
        .unwrap_or(0.0);
    let builder = by_id(doc, "builder").get_bounding_client_rect();
    let stages = by_id(doc, "stage-dark").get_bounding_client_rect();
    let editing = builder.top() < vh - 120.0 && builder.bottom() > 160.0;
    let preview_visible = stages.top() < vh - 70.0 && stages.bottom() > 90.0;
    let show = editing && !preview_visible;
    by_id(doc, "mini-preview")
        .unchecked_into::<HtmlElement>()
        .set_hidden(!show);
    if let Some(body) = doc.body() {
        let _ = body.class_list().toggle_with_force("mini-on", show);
    }
}

/// The "Selected" row above the animation window: what's ticked, even when scrolled away.
fn show_picked(doc: &Document, anims: &[Anim]) -> Result<(), JsValue> {
    let row = by_id(doc, "anim-picked");
    row.set_inner_html("");
    if anims.is_empty() {
        row.set_text_content(Some("No animation yet. Tick some below; they stack."));
        return Ok(());
    }
    let lead = doc.create_element("span")?;
    lead.set_text_content(Some("Selected:"));
    row.append_child(&lead)?;
    for a in anims {
        let b = doc.create_element("button")?;
        b.set_attribute("type", "button")?;
        b.set_attribute("class", "chip")?;
        b.set_attribute("data-anim", a.name())?;
        b.set_attribute("aria-label", &format!("Remove {}", a.name()))?;
        b.set_text_content(Some(&format!("{} ×", a.name())));
        row.append_child(&b)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- how maxxed is your README?

fn init_check(app: &Shared) -> Result<(), JsValue> {
    let doc = app.borrow().doc.clone();
    let app = app.clone();
    on(&by_id(&doc, "check-form"), "submit", move |e| {
        e.prevent_default();
        let app = app.clone();
        spawn_local(async move { report(run_check(&app).await) });
    });
    Ok(())
}

async fn run_check(app: &Shared) -> Result<(), JsValue> {
    let doc = app.borrow().doc.clone();
    let value = input(&doc, "check-repo").value();
    // dev builds (`--dev-readme`): pasted README text plays a real repo's README, all the
    // way through (score, levels, trophies), so every level can be tried without GitHub
    if cfg!(feature = "dev-readme") && readme::looks_like_readme(&value) {
        let (owner, repo) = DEV_REPO;
        return finish_check(app, owner, repo, &readme::Report::from_text(&value));
    }
    let Some((owner, repo)) = readme::parse_repo(&value) else {
        return check_message(
            &doc,
            "That's not a repo, chief. Try owner/repo, or paste its github.com link.",
        );
    };
    // this very site's repo isn't measured: it's simply the best one
    if owner.eq_ignore_ascii_case(REPO.0) && repo.eq_ignore_ascii_case(REPO.1) {
        show_own_repo(&doc)?;
        award(app, "meta");
        return Ok(());
    }
    check_message(&doc, &format!("Measuring the drip on {owner}/{repo}…"))?;
    match fetch_readme(&owner, &repo).await {
        Ok(html) => finish_check(app, &owner, &repo, &readme::Report::from_html(&html)),
        Err(msg) => check_message(&doc, &msg),
    }
}

/// The repo pasted README text pretends to be (dev builds only).
const DEV_REPO: (&str, &str) = ("octocat", "hello-world");

/// Show a README's report, and count it toward the levels and trophies.
fn finish_check(
    app: &Shared,
    owner: &str,
    repo: &str,
    report: &readme::Report,
) -> Result<(), JsValue> {
    show_report(app, &format!("{owner}/{repo}'s README"), report)?;
    let new = {
        let mut a = app.borrow_mut();
        let level = report.level(a.catalog);
        a.achievements
            .checked(level, &format!("{owner}/{repo}"), js_sys::Date::now())
    };
    save_achievements(app);
    celebrate(app, &new);
    Ok(())
}

/// The README, rendered to HTML by GitHub. Straight from this browser to GitHub's API.
async fn fetch_readme(owner: &str, repo: &str) -> Result<String, String> {
    let offline = |_| "Couldn't reach GitHub. Check your connection and run it back.".to_string();
    let init = RequestInit::new();
    init.set_method("GET");
    let headers = Headers::new().map_err(offline)?;
    headers
        .set("Accept", "application/vnd.github.html+json")
        .map_err(offline)?;
    init.set_headers(&headers);
    let request = Request::new_with_str_and_init(&readme::readme_api_url(owner, repo), &init)
        .map_err(offline)?;
    let response: Response = JsFuture::from(window().fetch_with_request(&request))
        .await
        .map_err(offline)?
        .dyn_into()
        .map_err(offline)?;
    match response.status() {
        200 => JsFuture::from(response.text().map_err(offline)?)
            .await
            .map_err(offline)?
            .as_string()
            .ok_or_else(|| "GitHub sent something unexpected. Try again.".into()),
        404 => Err(format!(
            "No public README at {owner}/{repo}."
        )),
        403 | 429 => Err("GitHub says you checked too hard (60 an hour without a login). Touch grass and come back later.".into()),
        status => Err(format!("GitHub answered {status}. Run it back in a moment.")),
    }
}

/// A one-line status (working, or what went wrong), replacing any earlier result.
/// badgemaxxing's own repo: (owner, name).
const REPO: (&str, &str) = ("I-Azy-I", "badgemaxxing");

/// What the check says about badgemaxxing's own README, instead of a score.
fn show_own_repo(doc: &Document) -> Result<(), JsValue> {
    let out = by_id(doc, "check-result");
    out.set_inner_html("");
    let card = doc.create_element("div")?;
    card.set_attribute("class", "check-self")?;
    let title = doc.create_element("p")?;
    title.set_attribute("class", "check-self-title")?;
    title.set_text_content(Some("Oh, this one."));
    let text = doc.create_element("p")?;
    text.set_text_content(Some(
        "No measuring needed: this is a certified GOAT repo, maxxed all the way out. 10/10, would star again.",
    ));
    let star = doc.create_element("a")?;
    star.set_attribute("class", "star-link")?;
    star.set_attribute("href", &format!("https://github.com/{}/{}", REPO.0, REPO.1))?;
    star.set_attribute("rel", "noopener")?;
    star.set_attribute("target", "_blank")?;
    star.set_text_content(Some("⭐ Star it on GitHub"));
    card.append_child(&title)?;
    card.append_child(&text)?;
    card.append_child(&star)?;
    out.append_child(&card)?;
    by_id(doc, "check-suggest-wrap")
        .unchecked_into::<HtmlElement>()
        .set_hidden(true);
    Ok(())
}

fn check_message(doc: &Document, msg: &str) -> Result<(), JsValue> {
    let out = by_id(doc, "check-result");
    out.set_inner_html("");
    let p = doc.create_element("p")?;
    p.set_attribute("class", "check-note")?;
    p.set_text_content(Some(msg));
    out.append_child(&p)?;
    by_id(doc, "check-suggest-wrap")
        .unchecked_into::<HtmlElement>()
        .set_hidden(true);
    Ok(())
}

/// `whose` names the README: "vitejs/vite's README".
fn show_report(app: &Shared, whose: &str, r: &readme::Report) -> Result<(), JsValue> {
    let a = app.borrow();
    let doc = &a.doc;
    let el = |tag: &str, class: &str, text: &str| -> Result<Element, JsValue> {
        let e = doc.create_element(tag)?;
        if !class.is_empty() {
            e.set_attribute("class", class)?;
        }
        if !text.is_empty() {
            e.set_text_content(Some(text));
        }
        Ok(e)
    };
    let out = by_id(doc, "check-result");
    out.set_inner_html("");
    let n = r.badges.len();
    let points = r.points(a.catalog);
    let level = r.level(a.catalog);
    let rank = &levels::LEVELS[level];

    // the score: a big number (or ∞), the rank, and a meter that fills up to the top level
    let score = el("div", "check-score", "")?;
    let big = el(
        "span",
        "check-n",
        &points.map_or("∞".to_string(), |p| p.to_string()),
    )?;
    big.append_child(el("small", "", "pts")?.as_ref())?;
    score.append_child(&big)?;
    let words = el("div", "", "")?;
    words.append_child(el("p", "check-rank", rank.name)?.as_ref())?;
    words.append_child(el("p", "check-tagline", rank.tagline)?.as_ref())?;
    let sub = format!("{n} badge{} in {whose}", if n == 1 { "" } else { "s" });
    words.append_child(el("p", "check-sub", &sub)?.as_ref())?;
    score.append_child(&words)?;
    out.append_child(&score)?;
    let top = levels::LEVELS[levels::TOP].min;
    let meter = el("div", "check-meter", "")?;
    meter.set_attribute("role", "img")?;
    meter.set_attribute("aria-label", rank.name)?;
    let fill = el("span", "", "")?;
    fill.unchecked_ref::<HtmlElement>().style().set_property(
        "width",
        &format!("{}%", points.map_or(100, |p| p.min(top) * 100 / top)),
    )?;
    meter.append_child(&fill)?;
    out.append_child(&meter)?;

    // where they come from, and the links themselves (as text: loading them would
    // tell those services about this visit)
    if n > 0 {
        let services = el("ul", "check-services", "")?;
        for (name, count) in r.by_service() {
            let li = el("li", "", "")?;
            li.append_child(el("b", "", name)?.as_ref())?;
            li.append_with_str_1(&format!(" × {count}"))?;
            services.append_child(&li)?;
        }
        out.append_child(&services)?;
        let details = el("details", "check-links", "")?;
        details.append_child(el("summary", "", "See the badge links")?.as_ref())?;
        let list = el("ol", "", "")?;
        for (url, points, why) in r.scored(a.catalog) {
            let li = el("li", "", "")?;
            let gave = points.map_or("+∞".to_string(), |p| format!("+{p}"));
            li.append_child(el("span", "pts", &format!("{gave} · {why}"))?.as_ref())?;
            li.append_child(el("code", "", url)?.as_ref())?;
            list.append_child(&li)?;
        }
        details.append_child(&list)?;
        out.append_child(&details)?;
    }

    // what's missing, from the gallery
    // a fresh handful of Maxxing badges every time
    let seed = (js_sys::Math::random() * 9_007_199_254_740_991.0) as u64;
    let suggestions = r.suggestions(a.catalog, seed);
    let suggest = by_id(doc, "check-suggest");
    suggest.set_inner_html("");
    for b in &suggestions {
        if let Some(i) = a.catalog.badges.iter().position(|x| std::ptr::eq(x, *b)) {
            suggest.append_child(badge_card(&a, i)?.as_ref())?;
        }
    }
    by_id(doc, "check-suggest-wrap")
        .unchecked_into::<HtmlElement>()
        .set_hidden(suggestions.is_empty());
    Ok(())
}

// ---------------------------------------------------------------- achievements

/// Where achievements are kept in the browser: the signed save, and its disguised copy.
const SAVE_KEY: &str = "badgemaxxing.achievements";
const BACKUP_KEY: &str = "badgemaxxing.prefs";

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn init_achievements(app: &Shared) -> Result<(), JsValue> {
    let store = storage();
    let read = |key: &str| store.as_ref().and_then(|s| s.get_item(key).ok().flatten());
    let loaded = achievements::load(
        read(SAVE_KEY).as_deref(),
        read(BACKUP_KEY).as_deref(),
        js_sys::Date::now(),
    );
    app.borrow_mut().achievements = loaded.achievements;
    // dev builds (`--all-trophies`): everything on the shelf, nothing saved
    if cfg!(feature = "all-trophies") {
        app.borrow_mut().achievements = achievements::everything(js_sys::Date::now());
        web_sys::console::log_1(&"badgemaxxing: all-trophies dev build, nothing is saved".into());
    }
    save_achievements(app);
    if loaded.tampered && !cfg!(feature = "all-trophies") {
        celebrate(
            app,
            &achievements::find(achievements::HACKER)
                .into_iter()
                .collect::<Vec<_>>(),
        );
    }

    let doc = app.borrow().doc.clone();
    let clicked = app.clone();
    on(&by_id(&doc, "achv-grid"), "click", move |e| {
        let Some(id) = closest(&e, "[data-achv]").and_then(|b| b.get_attribute("data-achv")) else {
            return;
        };
        let text = achievement_snippet(&clicked.borrow(), &id);
        if let Some(text) = text {
            copy(&clicked, text, COPIED.into());
        }
    });
    {
        let app = app.clone();
        on(&by_id(&doc, "pops"), "click", move |e| {
            if let Some(id) = closest(&e, "[data-achv]").and_then(|b| b.get_attribute("data-achv"))
            {
                let text = achievement_snippet(&app.borrow(), &id);
                if let Some(text) = text {
                    copy(&app, text, COPIED.into());
                }
                return;
            }
            if closest(&e, "[data-close]").is_some() {
                if let Some(card) = closest(&e, ".pop-card") {
                    dismiss(&card);
                }
            }
        });
    }
    {
        let doc2 = doc.clone();
        on(
            &doc.document_element().ok_or("no <html>")?,
            "keydown",
            move |e| {
                if e.unchecked_ref::<web_sys::KeyboardEvent>().key() == "Escape" {
                    hide_unlocked(&doc2);
                }
            },
        );
    }
    render_achievements(&app.borrow())
}

/// Save, after making sure nobody edited the save since this page last wrote it.
fn save_achievements(app: &Shared) {
    if cfg!(feature = "all-trophies") {
        return; // a dev build must not overwrite anyone's real progress
    }
    let Some(store) = storage() else {
        return; // private mode and the like: achievements just last as long as the page
    };
    let edited = {
        let a = app.borrow();
        let now = store.get_item(SAVE_KEY).ok().flatten();
        a.last_saved.is_some() && now != a.last_saved
    };
    if edited {
        // the in-memory state is the genuine one; whoever edited the save gets a souvenir
        let new =
            app.borrow_mut()
                .achievements
                .unlock(achievements::HACKER, js_sys::Date::now(), "");
        if new {
            celebrate_later(app);
        }
    }
    let mut a = app.borrow_mut();
    let text = a.achievements.to_storage();
    let _ = store.set_item(SAVE_KEY, &text);
    let _ = store.set_item(BACKUP_KEY, &achievements::to_backup(&a.achievements));
    a.last_saved = Some(text);
}

/// Toast for the hacker badge after the current save has finished.
fn celebrate_later(app: &Shared) {
    let app = app.clone();
    after(0, move || {
        celebrate(
            &app,
            &achievements::find(achievements::HACKER)
                .into_iter()
                .collect::<Vec<_>>(),
        );
    });
}

/// Unlock one achievement by id, celebrating if it's new.
fn award(app: &Shared, id: &str) {
    let new = app
        .borrow_mut()
        .achievements
        .unlock(id, js_sys::Date::now(), "");
    if new {
        save_achievements(app);
        celebrate(app, &achievements::find(id).into_iter().collect::<Vec<_>>());
    }
}

fn celebrate(app: &Shared, new: &[&'static Achievement]) {
    if new.is_empty() {
        return;
    }
    report(render_achievements(&app.borrow()));
    report(show_unlocked(&app.borrow(), new));
}

/// A card in the top-right corner for each newly unlocked trophy: the badge, how it
/// was earned, and a copy button. It slides away by itself after a few seconds.
fn show_unlocked(a: &App, new: &[&'static Achievement]) -> Result<(), JsValue> {
    let doc = &a.doc;
    let stack = by_id(doc, "pops");
    for achievement in new {
        let card = doc.create_element("div")?;
        card.set_attribute("class", "pop-card")?;
        let head = doc.create_element("div")?;
        head.set_attribute("class", "pop-head")?;
        let kicker = doc.create_element("span")?;
        kicker.set_text_content(Some("🏆 Trophy unlocked"));
        head.append_child(&kicker)?;
        let close = doc.create_element("button")?;
        close.set_attribute("type", "button")?;
        close.set_attribute("data-close", "")?;
        close.set_attribute("aria-label", "Close")?;
        close.set_text_content(Some("×"));
        head.append_child(&close)?;
        card.append_child(&head)?;
        if let Some(svg) = achievements::render_badge(achievement, Some(150)) {
            let art = doc.create_element("div")?;
            art.set_attribute("class", "pop-art")?;
            art.append_child(badge_img(doc, &svg, achievement.title)?.as_ref())?;
            card.append_child(&art)?;
        }
        let title = doc.create_element("strong")?;
        title.set_text_content(Some(achievement.title));
        card.append_child(&title)?;
        if let Some(e) = a.achievements.earned.get(achievement.id) {
            let how = doc.create_element("p")?;
            how.set_text_content(Some(&achievement.how_earned(e)));
            card.append_child(&how)?;
        }
        let copy = doc.create_element("button")?;
        copy.set_attribute("type", "button")?;
        copy.set_attribute("data-achv", achievement.id)?;
        copy.set_text_content(Some("Copy for README"));
        card.append_child(&copy)?;
        stack.append_child(&card)?;
        after(8000, move || dismiss(&card));
    }
    Ok(())
}

/// Slide a trophy card out, then remove it.
fn dismiss(card: &Element) {
    let _ = card.class_list().add_1("leaving");
    let card = card.clone();
    after(300, move || card.remove());
}

fn hide_unlocked(doc: &Document) {
    // dismissing marks a card as leaving, so this visits each card once
    let stack = by_id(doc, "pops");
    while let Ok(Some(card)) = stack.query_selector(".pop-card:not(.leaving)") {
        dismiss(&card);
    }
}

/// The README text for an unlocked achievement's badge.
fn achievement_snippet(a: &App, id: &str) -> Option<String> {
    let achievement = achievements::find(id).filter(|x| a.achievements.has(x.id))?;
    let path = achievements::badge_path(achievement)?;
    let alt = achievement.title;
    Some(format!("[![{alt}]({api}{path})]({api})", api = a.api))
}

/// The shelf: only what's been earned, nothing else, not even a hint.
fn render_achievements(a: &App) -> Result<(), JsValue> {
    let doc = &a.doc;
    let shelf = by_id(doc, "achv-grid");
    shelf.set_inner_html("");
    let earned: Vec<_> = achievements::ALL
        .iter()
        .filter(|x| a.achievements.has(x.id))
        .collect();
    for achievement in &earned {
        let Some(svg) = achievements::render_badge(achievement, Some(110)) else {
            continue;
        };
        let item = doc.create_element("button")?;
        item.set_attribute("type", "button")?;
        item.set_attribute("class", "achv")?;
        item.set_attribute("data-achv", achievement.id)?;
        let when = a
            .achievements
            .earned
            .get(achievement.id)
            .map_or(String::new(), |e| {
                let date = js_sys::Date::new(&JsValue::from_f64(e.at))
                    .to_locale_date_string("en", &JsValue::UNDEFINED)
                    .as_string()
                    .unwrap_or_default();
                let with = if e.repo.is_empty() {
                    String::new()
                } else {
                    format!(" with {}", e.repo)
                };
                format!(" · {date}{with}")
            });
        item.set_attribute(
            "title",
            &format!("{}{when}. Click to copy for your README", achievement.title),
        )?;
        item.append_child(badge_img(doc, &svg, achievement.title)?.as_ref())?;
        let name = doc.create_element("span")?;
        name.set_text_content(Some(achievement.title));
        item.append_child(&name)?;
        if let Some(e) = a.achievements.earned.get(achievement.id) {
            let how = doc.create_element("small")?;
            how.set_text_content(Some(&achievement.how_earned(e)));
            item.append_child(&how)?;
        }
        shelf.append_child(&item)?;
    }
    // the shelf, and its link, only exist once there's something on it
    let none = earned.is_empty();
    by_id(doc, "achievements")
        .unchecked_into::<HtmlElement>()
        .set_hidden(none);
    by_id(doc, "achv-nav")
        .unchecked_into::<HtmlElement>()
        .set_hidden(none);
    set_text(doc, "achv-count", &earned.len().to_string());
    Ok(())
}
