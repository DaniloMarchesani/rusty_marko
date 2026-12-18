//! The main writing area: a centered text column that fills the window.

use std::{ops::Range, sync::Arc};

use eframe::egui::{
    self, Align2, CornerRadius, CursorIcon, FontId, Frame, Galley, Id, Margin, Pos2, Rect,
    RichText, Role, ScrollArea, Sense, Shape, Stroke, TextBuffer, TextEdit, Ui, WidgetInfo, pos2,
    text::{CCursor, CCursorRange, CharIndex},
    text_edit::TextEditState,
    vec2,
};

use rusty_marko_core::{
    models::{Buffer, Settings, StyledSpan},
    services::HighlightCache,
};

use crate::{
    state::view::ViewOptions,
    views::{
        chrome,
        code_colors::CodeColors,
        cursor,
        render::{self, BlockKind, RenderOptions},
        theme::{self, Palette},
    },
};

/// Smallest gap between the text and the window edges; leaves room for block decorations.
const MIN_SIDE_GAP: f32 = 40.0;
/// Space above the text. Leaves the window's top strip, which acts as the title bar on macOS
/// and holds the document's name, free of text.
const TOP_PADDING: f32 = chrome::HEADER_HEIGHT + 16.0;
/// Size of the document's name in the top strip, and its room from the strip's ends.
const TITLE_SIZE: f32 = 13.0;
const TITLE_SIDE_MARGIN: f32 = 80.0;
/// Shown in an empty document.
const PLACEHOLDER: &str = "Start writing…";
/// Thickness of the line a thematic break (`---`) becomes.
const RULE_WIDTH: f32 = 1.0;
/// Space after the last line, so it never sits on the status bar.
const BOTTOM_PADDING: f32 = 48.0;
/// How far a code block's box reaches beyond the text, horizontally and vertically.
const CODE_BOX_PADDING: Margin = Margin::symmetric(14, 10);
/// Corner radius of a code block's box.
const CODE_BOX_RADIUS: u8 = 8;
/// Quote bar: width, and distance from the text.
const QUOTE_BAR_WIDTH: f32 = 3.0;
const QUOTE_BAR_GAP: f32 = 14.0;
/// Radius of the dot drawn for a list bullet, relative to the body text size.
const BULLET_RADIUS_SCALE: f32 = 0.17;
/// Side of a task's checkbox, relative to the body text size.
const CHECKBOX_SCALE: f32 = 0.95;

/// What the app asks of the editor for this frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct EditorRequest<'a> {
    /// Take keyboard focus.
    pub focus: bool,
    /// Move the cursor to this character index (e.g. after undo).
    pub cursor: Option<usize>,
    /// Display options from the View menu.
    pub view: ViewOptions,
    /// Where the cursor was last seen, as a character index; decides which line is revealed.
    pub last_cursor: usize,
    /// The document's name, shown centered above the text (not part of it).
    pub title: &'a str,
    /// The user's settings: text size and cursor width.
    pub settings: Settings,
}

/// What happened in the editor during this frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct EditorOutput {
    /// The user changed the text.
    pub changed: bool,
    /// Cursor position as a character index, if the editor has a cursor.
    pub cursor: Option<usize>,
    /// A link was `Cmd/Ctrl`-clicked: the byte offset clicked, for the app to follow it.
    pub open_link: Option<usize>,
}

/// What the editor keeps between frames so that a frame where nothing changed stays cheap,
/// even for a large document: the parsed spans, and the decorations of the last galley.
///
/// The galley itself is not kept here: egui's own cache holds it, and drops it when the font
/// atlas is rebuilt (on a theme switch, or when the atlas fills up). A galley kept past that
/// would point at glyphs that no longer exist and draw nothing.
#[derive(Debug, Default)]
pub struct EditorCache {
    highlight: HighlightCache,
    /// Start of the line of dashes the user is typing under a paragraph (a setext underline,
    /// for now): Enter at its end turns it into a horizontal rule, see [`dashes_to_rule`].
    typed_dashes: Option<usize>,
    /// Start of the empty line the cursor is on, when a horizontal rule is right below it:
    /// text typed there must not turn the rule into a heading underline, see [`keep_rule_apart`].
    blank_above_rule: Option<usize>,
    /// The tables of the last layout whose syntax is hidden, lined up, and what they were
    /// computed for: the parse, the options and the palette.
    tables: Vec<render::TableGeometry>,
    tables_key: Option<(u64, RenderOptions, *const Palette)>,
    /// Syntax highlighting of code blocks, and the token colors of the last text, with the
    /// parse and palette they were computed for.
    code_colors: CodeColors,
    code_tokens: Vec<(Range<usize>, egui::Color32)>,
    code_key: Option<(u64, bool)>,
    decorations: Option<CachedDecorations>,
    /// The cursor last frame, and when it last moved or the text changed: a cursor the
    /// editor draws itself blinks from that moment, like egui's own.
    cursor_seen: Option<CCursorRange>,
    cursor_moved_at: f64,
    /// Where the text was drawn last frame, for tests to find the checkboxes on screen.
    #[cfg(test)]
    origin: Pos2,
}

/// Decoration shapes of a galley, relative to its top-left corner.
#[derive(Debug)]
struct CachedDecorations {
    galley: Arc<Galley>,
    width: f32,
    shapes: Vec<Shape>,
    /// Where each task checkbox is, and the byte of the character between its brackets.
    checkboxes: Vec<(Rect, usize)>,
}

impl EditorCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// The galley of `text`, from egui's cache when it holds it.
    fn galley(
        &mut self,
        ui: &Ui,
        text: &str,
        palette: &Palette,
        options: RenderOptions,
        wrap_width: f32,
    ) -> Arc<Galley> {
        // Parses now if the text changed, so the parse count below is current.
        self.highlight.get(text);
        // Measuring every cell is cheap but not free: only when something changed.
        let key = (
            self.highlight.parse_count(),
            options,
            std::ptr::from_ref(palette),
        );
        if self.tables_key != Some(key) {
            let (spans, tables) = self.highlight.get_with_tables(text);
            self.tables = if tables.is_empty() {
                Vec::new()
            } else {
                let mut measure = |job| ui.fonts_mut(|fonts| fonts.layout_job(job)).size().x;
                render::table_geometry(text, spans, tables, palette, options, &mut measure)
            };
            self.tables_key = Some(key);
        }
        // `DARK` is a const: compare a color, not the address.
        let dark = palette.background == theme::DARK.background;
        let code_key = (self.highlight.parse_count(), dark);
        if self.code_key != Some(code_key) {
            let spans = self.highlight.get(text);
            self.code_tokens = code_tokens(&mut self.code_colors, text, spans, dark);
            self.code_key = Some(code_key);
        }
        let (spans, _) = self.highlight.get_with_tables(text);
        let extras = render::LayoutExtras {
            tables: &self.tables,
            code_colors: &self.code_tokens,
        };
        let mut job = render::layout_job_with(text, spans, palette, options, extras);
        job.wrap.max_width = wrap_width;
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    }
}

/// The colors of every token in the code blocks of `text` that name a known language, by byte
/// range of the text, in order.
fn code_tokens(
    colors: &mut CodeColors,
    text: &str,
    spans: &[StyledSpan],
    dark: bool,
) -> Vec<(Range<usize>, egui::Color32)> {
    let bodies = render::code_bodies(text, spans);
    let mut tokens = Vec::new();
    for (language, body) in &bodies {
        if let Some(block) = colors.colors(language, &text[body.clone()], dark) {
            let shift = |range: &Range<usize>| body.start + range.start..body.start + range.end;
            tokens.extend(block.iter().map(|(range, color)| (shift(range), *color)));
        }
    }
    let current: Vec<(&str, &str)> = bodies
        .iter()
        .map(|(language, body)| (*language, &text[body.clone()]))
        .collect();
    colors.retain(&current);
    tokens
}

/// Shows the editor in the central panel, rendering Markdown live.
pub fn show(
    ui: &mut Ui,
    buffer: &mut Buffer,
    cache: &mut EditorCache,
    request: EditorRequest<'_>,
) -> EditorOutput {
    let frame = Frame::central_panel(ui.style()).inner_margin(0);
    egui::CentralPanel::default()
        .frame(frame)
        .show(ui, |ui| text_column(ui, buffer, cache, request))
        .inner
}

fn text_column(
    ui: &mut Ui,
    buffer: &mut Buffer,
    cache: &mut EditorCache,
    request: EditorRequest<'_>,
) -> EditorOutput {
    let palette = theme::palette(ui.ctx().theme());
    let id = Id::unique("editor");
    if let Some(cursor) = request.cursor {
        move_cursor(ui.ctx(), id, cursor);
    }

    // Read before the scroll area: inside it the available height is unbounded.
    let viewport_height = ui.available_height();
    let area = ui.max_rect();

    let output = ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let max_width = request.view.text_width.max_points();
            let (side_gap, width) = column_layout(ui.available_width(), max_width);
            ui.add_space(TOP_PADDING);
            let output = ui
                .horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(side_gap);
                    // Reserved now, filled once the text is laid out: decorations go behind it.
                    let decorations = ui.painter().add(Shape::Noop);

                    let mut layouter = |ui: &Ui, text: &dyn TextBuffer, wrap_width: f32| {
                        let text = text.as_str();
                        let options = RenderOptions {
                            hide_markers: !request.view.show_syntax,
                            cursor: Some(byte_offset(text, request.last_cursor)),
                            font_size: request.settings.font_size,
                        };
                        cache.galley(ui, text, palette, options, wrap_width)
                    };
                    let min_height = (viewport_height - TOP_PADDING).max(0.0);
                    // egui's own cursor is as tall as the whole row, line spacing included: hide
                    // it, the editor draws the chosen shape at the height of the letters below.
                    ui.visuals_mut().text_cursor.stroke.color = egui::Color32::TRANSPARENT;
                    let output = TextEdit::multiline(buffer.text_mut())
                        .id(id)
                        .frame(Frame::NONE)
                        .margin(Margin::ZERO)
                        .font(FontId::proportional(request.settings.font_size))
                        .layouter(&mut layouter)
                        // The name screen readers announce; the visible hint is drawn below,
                        // lined up with the cursor.
                        .hint_text(egui::text::LayoutJob::single_section(
                            PLACEHOLDER.to_owned(),
                            egui::TextFormat {
                                color: egui::Color32::TRANSPARENT,
                                ..egui::TextFormat::default()
                            },
                        ))
                        .desired_width(width)
                        // Fill the viewport so a click anywhere below the text still focuses it.
                        .min_size(vec2(width, min_height))
                        .lock_focus(true)
                        .show(ui);

                    // An empty document shows a hint, laid out like the text it stands for, so
                    // the cursor lines up with it as with a first typed letter.
                    let placeholder = buffer.text().is_empty().then(|| {
                        let job = render::placeholder_job(
                            PLACEHOLDER,
                            palette,
                            request.settings.font_size,
                        );
                        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
                        ui.painter()
                            .galley(output.galley_pos, galley.clone(), palette.text);
                        galley
                    });

                    let fresh = cache.decorations.as_ref().is_some_and(|cached| {
                        Arc::ptr_eq(&cached.galley, &output.galley) && cached.width == width
                    });
                    if !fresh {
                        let text = buffer.text();
                        let spans = cache.highlight.get(text);
                        let options = RenderOptions {
                            hide_markers: !request.view.show_syntax,
                            cursor: Some(byte_offset(text, request.last_cursor)),
                            font_size: request.settings.font_size,
                        };
                        let bullets = render::concealed_bullets(text, spans, options);
                        let galley = &output.galley;
                        let mut shapes =
                            block_decorations(ui, galley, Pos2::ZERO, width, text, spans, palette);
                        let radius = request.settings.font_size * BULLET_RADIUS_SCALE;
                        shapes.extend(bullet_dots(
                            galley,
                            Pos2::ZERO,
                            text,
                            &bullets,
                            radius,
                            palette,
                        ));
                        shapes.extend(table_grids(
                            galley,
                            text,
                            &cache.tables,
                            request.settings.font_size,
                            palette,
                        ));
                        let rules = render::concealed_rules(text, spans, options);
                        shapes.extend(rule_lines(galley, text, &rules, width, palette));
                        let emoji = render::concealed_emoji(text, spans, options);
                        shapes.extend(emoji_shapes(
                            ui,
                            galley,
                            text,
                            &emoji,
                            request.settings.font_size,
                            palette,
                        ));
                        let boxes = render::concealed_checkboxes(spans, options);
                        let side = request.settings.font_size * CHECKBOX_SCALE;
                        let checkboxes = checkbox_rects(galley, text, &boxes, side);
                        for ((rect, _), checkbox) in checkboxes.iter().zip(&boxes) {
                            shapes.extend(checkbox_shapes(*rect, checkbox.checked, palette));
                        }
                        cache.decorations = Some(CachedDecorations {
                            galley: galley.clone(),
                            width,
                            shapes,
                            checkboxes,
                        });
                    }
                    let mut toggled = false;
                    #[cfg(test)]
                    {
                        cache.origin = output.galley_pos;
                    }
                    if let Some(cached) = &cache.decorations {
                        let mut shapes = Shape::Vec(cached.shapes.clone());
                        shapes.translate(output.galley_pos.to_vec2());
                        ui.painter().set(decorations, shapes);
                        // Added after the text, so a click on a box reaches it and not the text
                        // (which would move the cursor there and show the box's syntax).
                        for &(rect, byte) in &cached.checkboxes {
                            let rect = rect.translate(output.galley_pos.to_vec2());
                            let response = ui
                                .interact(rect, id.with(("task", byte)), Sense::click())
                                .on_hover_cursor(CursorIcon::PointingHand);
                            let checked = buffer.text().get(byte..=byte) != Some(" ");
                            response.widget_info(|| {
                                WidgetInfo::selected(Role::CheckBox, true, checked, "Task")
                            });
                            if response.clicked() {
                                toggled |= toggle_task(buffer.text_mut(), byte);
                            }
                        }
                    }

                    // Typora-like rules: see `keep_rule_apart`, `dashes_to_rule` and
                    // `render::rule_separators`.
                    let changed = output.response.changed();
                    let mut cursor_index = output.cursor_range.map(|range| range.primary.index.0);
                    if changed
                        && let Some(line) = cache.blank_above_rule.take()
                        && keep_rule_apart(buffer.text_mut(), line)
                    {
                        // Added after the cursor: it stays where it is.
                        toggled = true;
                    }
                    if let (Some(start), Some(index)) = (cache.typed_dashes, cursor_index) {
                        let cursor = byte_offset(buffer.text(), index);
                        if !same_line(buffer.text(), start, cursor) {
                            cache.typed_dashes = None;
                            if dashes_to_rule(buffer.text_mut(), start) {
                                if cursor > start {
                                    // The text moved one character down: so does the cursor.
                                    cursor_index = Some(index + 1);
                                }
                                toggled = true;
                            }
                        }
                    }
                    if changed && let Some(index) = cursor_index {
                        let text = buffer.text();
                        let cursor = byte_offset(text, index);
                        let spans = cache.highlight.get(text);
                        cache.typed_dashes = render::setext_in_progress(text, spans, cursor)
                            .and_then(|_| render::dash_line(text, cursor))
                            .map(|line| line.start);
                    }
                    // The hidden empty line between text and a rule is skipped over.
                    let selecting = output
                        .cursor_range
                        .is_some_and(|range| range.primary != range.secondary);
                    if let Some(index) = cursor_index
                        && !selecting
                    {
                        let text = buffer.text();
                        let cursor = byte_offset(text, index);
                        let separators = render::rule_separators(text, cache.highlight.get(text));
                        if separators.contains(&cursor) {
                            let before = cache.cursor_seen.map(|range| range.primary.index.0);
                            let upward = before.is_some_and(|before| before > index);
                            cursor_index = Some(if upward { index - 1 } else { index + 1 });
                        }
                    }
                    if cursor_index != output.cursor_range.map(|range| range.primary.index.0)
                        && let Some(index) = cursor_index
                    {
                        move_cursor(ui.ctx(), id, index);
                        ui.ctx().request_repaint();
                    }

                    cache.blank_above_rule = cursor_index.and_then(|index| {
                        let text = buffer.text();
                        let cursor = byte_offset(text, index);
                        blank_line_above_rule(text, cache.highlight.get(text), cursor)
                    });

                    let now = ui.input(|input| input.time);
                    if output.cursor_range != cache.cursor_seen || output.response.changed() {
                        cache.cursor_seen = output.cursor_range;
                        cache.cursor_moved_at = now;
                    }
                    if output.response.has_focus()
                        && ui.input(|input| input.focused)
                        && let Some(range) = output.cursor_range
                    {
                        let (visible, next_change) =
                            cursor::blink(ui.visuals(), now - cache.cursor_moved_at);
                        if visible {
                            // In an empty document, measured on the hint: its first letter.
                            let measured = placeholder.as_ref().unwrap_or(&output.galley);
                            let place = cursor::translated(
                                cursor::place(measured, range.primary, request.settings.font_size),
                                output.galley_pos,
                            );
                            cursor::paint(
                                ui.painter(),
                                place,
                                request.settings.cursor_style,
                                request.settings.cursor_width,
                                palette.accent,
                            );
                        }
                        ui.ctx().request_repaint_after_secs(next_change);
                    }

                    if request.focus {
                        output.response.request_focus();
                    }
                    if let Some(cursor) = request.cursor {
                        // Jumps (outline, undo) may land off-screen: bring the line into view.
                        let line = output
                            .galley
                            .pos_from_cursor(CCursor::new(CharIndex(cursor)))
                            .translate(output.galley_pos.to_vec2());
                        ui.scroll_to_rect(line.expand(48.0), None);
                    }
                    if toggled {
                        ui.ctx().request_repaint();
                    }
                    let open_link = link_under_pointer(ui, &output, buffer.text(), cache)
                        .filter(|_| output.response.clicked());
                    EditorOutput {
                        changed: output.response.changed() || toggled,
                        cursor: cursor_index,
                        open_link,
                    }
                })
                .inner;
            ui.add_space(BOTTOM_PADDING);
            output
        })
        .inner;
    centered_title(ui, area, request.title, palette);
    output
}

/// The document's name, small and centered in the window's top strip (the title bar on
/// macOS), above the text: it stays put while the text scrolls under it.
fn centered_title(ui: &mut Ui, area: Rect, title: &str, palette: &Palette) {
    let strip = area.with_max_y(area.top() + chrome::HEADER_HEIGHT);
    // Text scrolled up passes under the strip, not through the name.
    ui.painter().rect_filled(strip, 0.0, palette.background);
    let text = RichText::new(title)
        .font(FontId::new(
            TITLE_SIZE,
            egui::FontFamily::Name(theme::SEMIBOLD.into()),
        ))
        .color(palette.text_muted);
    // Clear of the window buttons and the panels' edges on both sides.
    let width = (strip.width() - 2.0 * TITLE_SIDE_MARGIN).max(0.0);
    let slot = Rect::from_center_size(strip.center(), vec2(width, strip.height()));
    ui.put(
        slot,
        egui::Label::new(text)
            .truncate()
            .selectable(false)
            .sense(egui::Sense::hover()),
    );
}

/// The document's title, large, above the text column.
/// A dot in place of each concealed list bullet, in screen coordinates.
fn bullet_dots(
    galley: &Galley,
    origin: Pos2,
    text: &str,
    bullets: &[usize],
    radius: f32,
    palette: &Palette,
) -> Vec<Shape> {
    let mut locate = Locator::new(galley, text);
    bullets
        .iter()
        .map(|&byte| {
            let index = locate.char_index(byte);
            let before = locate.rect(index);
            let after = locate.rect(index + 1);
            let center =
                pos2((before.left() + after.left()) / 2.0, before.center().y) + origin.to_vec2();
            Shape::circle_filled(center, radius, palette.text_muted)
        })
        .collect()
}

/// The byte offset of the link under the pointer while `Cmd/Ctrl` is held, if any, showing a
/// pointing hand over it: the gesture that opens links.
fn link_under_pointer(
    ui: &Ui,
    output: &egui::text_edit::TextEditOutput,
    text: &str,
    cache: &mut EditorCache,
) -> Option<usize> {
    let command = ui.input(|input| input.modifiers.command);
    let pointer = ui.input(|input| input.pointer.hover_pos())?;
    if !command || !output.response.hovered() {
        return None;
    }
    let local = pointer - output.galley_pos;
    let cursor = output.galley.cursor_from_pos(local);
    // `cursor_from_pos` snaps to the nearest character: make sure the pointer is on it.
    let left = output.galley.pos_from_cursor(cursor);
    let index = if local.x >= left.left() {
        cursor.index.0
    } else {
        cursor.index.0.checked_sub(1)?
    };
    let start = output
        .galley
        .pos_from_cursor(CCursor::new(CharIndex(index)));
    let end = output
        .galley
        .pos_from_cursor(CCursor::new(CharIndex(index + 1)));
    let on_glyph = start.left() <= local.x
        && local.x <= end.left().max(start.left())
        && start.top() <= local.y
        && local.y <= start.bottom();
    if !on_glyph {
        return None;
    }
    let byte = byte_offset(text, index);
    let spans = cache.highlight.get(text);
    let on_link = spans
        .iter()
        .find(|span| span.range.contains(&byte))
        .is_some_and(|span| span.style.link || span.style.footnote);
    if on_link {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    on_link.then_some(byte)
}

/// The grid of each lined-up table: a frame, the header's background, and lines between
/// rows and columns, relative to the galley.
fn table_grids(
    galley: &Galley,
    text: &str,
    tables: &[render::TableGeometry],
    font_size: f32,
    palette: &Palette,
) -> Vec<Shape> {
    let mut shapes = Vec::new();
    let mut locate = Locator::new(galley, text);
    let line = Stroke::new(1.0, palette.border);
    // Rows are as tall as their text; the grid leaves a little air above and below it.
    let air = font_size * 0.2;
    for table in tables {
        let mut row_rects: Vec<Rect> = Vec::new();
        for &start in &table.rows {
            let index = locate.char_index(start);
            row_rects.push(locate.rect(index));
        }
        let (Some(first), Some(last), Some(&right)) =
            (row_rects.first(), row_rects.last(), table.edges.last())
        else {
            continue;
        };
        let frame = Rect::from_min_max(
            pos2(0.0, first.top() - air),
            pos2(right, last.bottom() + air),
        );
        let header = Rect::from_min_max(frame.min, pos2(right, first.bottom()));
        let radius = CornerRadius::same(6);
        shapes.push(Shape::rect_filled(
            header,
            CornerRadius {
                sw: 0,
                se: 0,
                ..radius
            },
            palette.code_background,
        ));
        for rect in row_rects.iter().skip(1) {
            let y = rect.top();
            shapes.push(Shape::line_segment([pos2(0.0, y), pos2(right, y)], line));
        }
        for &x in &table.edges[1..table.edges.len() - 1] {
            shapes.push(Shape::line_segment(
                [pos2(x, frame.top()), pos2(x, frame.bottom())],
                line,
            ));
        }
        shapes.push(Shape::rect_stroke(
            frame,
            radius,
            line,
            egui::StrokeKind::Inside,
        ));
    }
    shapes
}

/// Each concealed shortcode's emoji, drawn in the room left before it, relative to the galley.
/// A line across the text column for each concealed thematic break, through the middle of
/// its row.
fn rule_lines(
    galley: &Galley,
    text: &str,
    rules: &[usize],
    width: f32,
    palette: &Palette,
) -> Vec<Shape> {
    let mut locate = Locator::new(galley, text);
    rules
        .iter()
        .map(|&start| {
            let index = locate.char_index(start);
            let row = locate.rect(index);
            let y = row.center().y;
            Shape::line_segment(
                [pos2(0.0, y), pos2(width, y)],
                Stroke::new(RULE_WIDTH, palette.marker),
            )
        })
        .collect()
}

fn emoji_shapes(
    ui: &Ui,
    galley: &Galley,
    text: &str,
    emoji: &[(usize, &str)],
    font_size: f32,
    palette: &Palette,
) -> Vec<Shape> {
    let mut locate = Locator::new(galley, text);
    let room = font_size * render::EMOJI_WIDTH_SCALE;
    emoji
        .iter()
        .map(|&(start, emoji)| {
            let index = locate.char_index(start);
            let after = locate.rect(index);
            let center = pos2(after.left() - room / 2.0, after.center().y);
            let glyph = ui.painter().layout_no_wrap(
                emoji.to_owned(),
                FontId::proportional(font_size),
                palette.text,
            );
            let position = Align2::CENTER_CENTER.anchor_size(center, glyph.size()).min;
            Shape::galley(position, glyph, palette.text)
        })
        .collect()
}

/// Where each concealed checkbox goes, relative to the galley, with the byte of the
/// character between its brackets (the one a click toggles).
fn checkbox_rects(
    galley: &Galley,
    text: &str,
    boxes: &[render::Checkbox],
    side: f32,
) -> Vec<(Rect, usize)> {
    let mut locate = Locator::new(galley, text);
    boxes
        .iter()
        .map(|checkbox| {
            let index = locate.char_index(checkbox.start);
            let left = locate.rect(index);
            let right = locate.rect(index + 3);
            let center = pos2((left.left() + right.left()) / 2.0, left.center().y);
            (
                Rect::from_center_size(center, vec2(side, side)),
                checkbox.start + 1,
            )
        })
        .collect()
}

/// A checkbox: an outline, or a filled box with a check mark.
fn checkbox_shapes(rect: Rect, checked: bool, palette: &Palette) -> Vec<Shape> {
    let radius = CornerRadius::same(3);
    if !checked {
        let stroke = Stroke::new(1.5, palette.text_muted);
        return vec![Shape::rect_stroke(
            rect.shrink(0.75),
            radius,
            stroke,
            egui::StrokeKind::Inside,
        )];
    }
    let at = |x: f32, y: f32| rect.lerp_inside(vec2(x, y));
    let mark = vec![at(0.25, 0.52), at(0.43, 0.7), at(0.76, 0.32)];
    vec![
        Shape::rect_filled(rect, radius, palette.accent),
        Shape::line(mark, Stroke::new(1.8, palette.background)),
    ]
}

/// The start of the line holding `cursor`, if it is empty and a horizontal rule of dashes is on
/// the next line (not the `---` closing front matter).
fn blank_line_above_rule(text: &str, spans: &[StyledSpan], cursor: usize) -> Option<usize> {
    let cursor = cursor.min(text.len());
    let start = text[..cursor].rfind('\n').map_or(0, |at| at + 1);
    let end = start + text[start..].find('\n')?;
    let next = render::dash_line(text, end + 1)?;
    let is_rule = spans
        .iter()
        .any(|span| span.style.thematic_break && span.range.contains(&next.start));
    (text[start..end].trim().is_empty() && is_rule).then_some(start)
}

/// After the user typed on the empty line starting at `line`, which sat above a horizontal
/// rule: puts an empty line back between their text and the rule, so the rule stays a rule
/// instead of underlining the text into a heading (as in Typora). Returns whether the text
/// changed.
fn keep_rule_apart(text: &mut String, line: usize) -> bool {
    let Some(end) = text[line..].find('\n').map(|at| line + at) else {
        return false;
    };
    let typed = !text[line..end].trim().is_empty();
    let rule_below = render::dash_line(text, end + 1).is_some_and(|dashes| dashes.len() >= 3);
    if !typed || !rule_below {
        return false;
    }
    text.insert(end, '\n');
    true
}

/// Once the cursor has left the dashes the user typed under a line of text (starting at
/// `start`), adds an empty line above them: three or more become a horizontal rule and the
/// text stays a paragraph, as in Typora (fewer are left alone). Returns whether the text
/// changed.
fn dashes_to_rule(text: &mut String, start: usize) -> bool {
    let Some(line) = render::dash_line(text, start) else {
        return false;
    };
    let line_start = text[..line.start].rfind('\n').map_or(0, |at| at + 1);
    if line.len() < 3 || line_start == 0 {
        return false;
    }
    let above_start = text[..line_start - 1].rfind('\n').map_or(0, |at| at + 1);
    if text[above_start..line_start - 1].trim().is_empty() {
        // Already apart from the text: a rule.
        return false;
    }
    text.insert(line_start, '\n');
    true
}

/// Whether bytes `a` and `b` of `text` are on the same line.
fn same_line(text: &str, a: usize, b: usize) -> bool {
    let (low, high) = (a.min(b).min(text.len()), a.max(b).min(text.len()));
    !text[low..high].contains('\n')
}

/// Checks or unchecks the task whose box holds the character at `byte`. Returns whether the
/// text changed.
fn toggle_task(text: &mut String, byte: usize) -> bool {
    let replacement = match text.get(byte..=byte) {
        Some(" ") => "x",
        Some("x" | "X") => " ",
        _ => return false,
    };
    text.replace_range(byte..=byte, replacement);
    true
}

/// A box behind each code block and a bar beside each quote, in screen coordinates.
fn block_decorations(
    ui: &Ui,
    galley: &Galley,
    origin: Pos2,
    width: f32,
    text: &str,
    spans: &[StyledSpan],
    palette: &Palette,
) -> Vec<Shape> {
    let mut shapes = Vec::new();
    let mut locate = Locator::new(galley, text);
    for block in render::blocks(text, spans) {
        let mut row_rect = |byte: usize| {
            let index = locate.char_index(byte);
            locate.rect(index).translate(origin.to_vec2())
        };
        let top = row_rect(block.range.start).min.y;
        let bottom = row_rect(block.range.end).max.y;
        match block.kind {
            BlockKind::Code => {
                let rect = Rect::from_min_max(pos2(origin.x, top), pos2(origin.x + width, bottom))
                    + CODE_BOX_PADDING;
                shapes.push(Shape::rect_filled(
                    rect,
                    CornerRadius::same(CODE_BOX_RADIUS),
                    palette.code_background,
                ));
                if let Some(language) = block.language {
                    let label = ui.painter().layout_no_wrap(
                        language.to_owned(),
                        FontId::proportional(11.5),
                        palette.text_muted,
                    );
                    let anchor = rect.right_top() + vec2(-10.0, 6.0);
                    let position = Align2::RIGHT_TOP.anchor_size(anchor, label.size()).min;
                    shapes.push(Shape::galley(position, label, palette.text_muted));
                }
            }
            BlockKind::Quote => {
                let x = origin.x - QUOTE_BAR_GAP;
                // An alert's bar spans its colored background, a little taller than the text.
                let reach = if block.alert.is_some() { 4.0 } else { 0.0 };
                let rect = Rect::from_min_max(
                    pos2(x - QUOTE_BAR_WIDTH, top - reach),
                    pos2(x, bottom + reach),
                );
                let color = block.alert.map_or_else(
                    || palette.accent_soft.gamma_multiply(0.7),
                    |kind| palette.alert(kind),
                );
                shapes.push(Shape::rect_filled(rect, CornerRadius::same(2), color));
                if let Some(kind) = block.alert {
                    // A faint wash of the alert's color behind its text.
                    let wash = Rect::from_min_max(
                        pos2(x, top - reach),
                        pos2(origin.x + width, bottom + reach),
                    );
                    shapes.push(Shape::rect_filled(
                        wash,
                        CornerRadius {
                            nw: 0,
                            sw: 0,
                            ne: 6,
                            se: 6,
                        },
                        palette.alert(kind).gamma_multiply(0.08),
                    ));
                }
            }
        }
    }
    shapes
}

/// Finds where characters are drawn in a galley, for positions given in increasing order.
///
/// Each lookup continues from the previous one, so locating every bullet of a long document
/// walks the text and the rows once, instead of once per bullet as
/// [`Galley::pos_from_cursor`] would.
struct Locator<'a> {
    galley: &'a Galley,
    text: &'a str,
    /// Last byte offset converted, and its character index.
    byte: usize,
    char: usize,
    /// Current row, and the character index where it starts.
    row: usize,
    row_start: usize,
}

impl<'a> Locator<'a> {
    fn new(galley: &'a Galley, text: &'a str) -> Self {
        Self {
            galley,
            text,
            byte: 0,
            char: 0,
            row: 0,
            row_start: 0,
        }
    }

    /// Character index of a byte offset, not before the previous one.
    fn char_index(&mut self, byte: usize) -> usize {
        if byte < self.byte {
            return self.text[..byte].chars().count();
        }
        self.char += self.text[self.byte..byte].chars().count();
        self.byte = byte;
        self.char
    }

    /// The 0-wide rectangle of the cursor before character `index`, like
    /// [`Galley::pos_from_cursor`].
    fn rect(&mut self, index: usize) -> Rect {
        if index < self.row_start {
            return self.galley.pos_from_cursor(CCursor::new(CharIndex(index)));
        }
        while let Some(row) = self.galley.rows.get(self.row) {
            if index <= self.row_start + row.char_count_excluding_newline().0 {
                let x = row.x_offset(CharIndex(index - self.row_start)) + row.pos.x;
                return Rect::from_min_max(pos2(x, row.min_y()), pos2(x, row.max_y()));
            }
            self.row_start += row.char_count_including_newline().0;
            self.row += 1;
        }
        self.galley.pos_from_cursor(CCursor::new(CharIndex(index)))
    }
}

/// Places the editor's cursor at a character index before it is drawn.
fn move_cursor(ctx: &egui::Context, id: Id, cursor: usize) {
    let mut state = TextEditState::load(ctx, id).unwrap_or_default();
    let position = CCursor::new(CharIndex(cursor));
    state
        .cursor
        .set_char_range(Some(CCursorRange::one(position)));
    state.store(ctx, id);
}

/// Byte offset of character index `char_index`, clamped to the end of the text.
fn byte_offset(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(byte, _)| byte)
}

/// Splits the available width into the left gap and the text column width, centering a
/// column at most `max_width` wide (`None`: as wide as the window allows).
fn column_layout(available_width: f32, max_width: Option<f32>) -> (f32, f32) {
    let width = (available_width - 2.0 * MIN_SIDE_GAP)
        .max(0.0)
        .min(max_width.unwrap_or(f32::INFINITY));
    let side_gap = ((available_width - width) / 2.0).max(0.0);
    (side_gap, width)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;

    impl EditorCache {
        /// The checkboxes as drawn last frame, in screen coordinates.
        fn checkboxes_on_screen(&self) -> Vec<Rect> {
            self.decorations.as_ref().map_or_else(Vec::new, |cached| {
                cached
                    .checkboxes
                    .iter()
                    .map(|(rect, _)| rect.translate(self.origin.to_vec2()))
                    .collect()
            })
        }
    }

    #[test]
    fn clicking_a_checkbox_toggles_the_task() {
        let state = (
            Buffer::from_saved("- [ ] one\n- [x] two\n"),
            EditorCache::new(),
        );
        let mut harness = Harness::new_ui_state(
            |ui, (buffer, cache): &mut (Buffer, EditorCache)| {
                let request = EditorRequest {
                    // Away from the tasks, so their boxes are drawn.
                    last_cursor: 20,
                    ..EditorRequest::default()
                };
                show(ui, buffer, cache, request);
            },
            state,
        );
        harness.run();
        let boxes = harness.state().1.checkboxes_on_screen();
        assert_eq!(boxes.len(), 2);

        let click = |harness: &mut Harness<'_, (Buffer, EditorCache)>, at: Pos2| {
            harness.hover_at(at);
            harness.drag_at(at);
            harness.drop_at(at);
            harness.run();
        };
        click(&mut harness, boxes[0].center());
        assert_eq!(harness.state().0.text(), "- [x] one\n- [x] two\n");
        click(&mut harness, boxes[1].center());
        assert_eq!(harness.state().0.text(), "- [x] one\n- [ ] two\n");
    }

    #[test]
    fn narrow_window_keeps_minimum_gaps() {
        assert_eq!(
            column_layout(600.0, Some(800.0)),
            (MIN_SIDE_GAP, 600.0 - 2.0 * MIN_SIDE_GAP)
        );
    }

    #[test]
    fn wide_window_centers_a_capped_column() {
        assert_eq!(column_layout(1800.0, Some(800.0)), (500.0, 800.0));
    }

    #[test]
    fn unlimited_column_fills_the_window() {
        assert_eq!(
            column_layout(1800.0, None),
            (MIN_SIDE_GAP, 1800.0 - 2.0 * MIN_SIDE_GAP)
        );
    }

    #[test]
    fn locator_agrees_with_egui() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let text =
                "# Title è\n\n- one ☕ long line that wraps around the narrow width\n- two\n";
            let mut job = egui::text::LayoutJob::simple(
                text.to_owned(),
                FontId::proportional(14.0),
                egui::Color32::WHITE,
                120.0,
            );
            job.wrap.max_width = 120.0;
            let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
            let mut locate = Locator::new(&galley, text);
            for (byte, _) in text.char_indices().chain([(text.len(), ' ')]) {
                let index = locate.char_index(byte);
                assert_eq!(index, text[..byte].chars().count());
                let expected = galley.pos_from_cursor(CCursor::new(CharIndex(index)));
                assert_eq!(locate.rect(index), expected, "byte {byte}");
            }
        });
        // Nothing renders here: drop the font atlas updates on purpose.
        output.textures_delta.clear();
    }

    #[test]
    fn cursor_below_a_heading_has_the_body_height() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let mut cache = EditorCache::new();
            let mut end_height = |text: &str| {
                let galley = cache.galley(ui, text, &theme::LIGHT, RenderOptions::default(), 600.0);
                let end = CCursor::new(CharIndex(text.chars().count()));
                galley.pos_from_cursor(end).height()
            };
            let body = end_height("Some text\n");
            assert_eq!(end_height("# Title\n"), body);
            assert_eq!(end_height("## Title\n\n"), body);
            assert!(
                end_height("# Title") > body,
                "on the heading line itself it is tall"
            );
            // Typing body text right under a heading.
            assert_eq!(end_height("## Big heading\nnormal text"), body);
        });
        // Nothing renders here: drop the font atlas updates on purpose.
        output.textures_delta.clear();
    }

    #[test]
    fn command_click_on_a_link_asks_to_open_it() {
        let text = "Go [there](#b) now\n";
        let state = (Buffer::from_saved(text), EditorCache::new(), None);
        let mut harness = Harness::new_ui_state(
            |ui, (buffer, cache, opened): &mut (Buffer, EditorCache, Option<usize>)| {
                let output = show(ui, buffer, cache, EditorRequest::default());
                *opened = output.open_link.or(*opened);
            },
            state,
        );
        harness.run();
        let galley_origin = harness.state().1.origin;
        // The middle of "there": about 5 characters in, on the first row.
        let at = galley_origin + vec2(45.0, 10.0);
        let click = |harness: &mut Harness<'_, _>, modifiers: egui::Modifiers| {
            harness.event(egui::Event::ModifiersChanged(modifiers));
            harness.hover_at(at);
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers,
            });
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers,
            });
            harness.run();
        };
        click(&mut harness, egui::Modifiers::NONE);
        assert_eq!(
            harness.state().2,
            None,
            "a plain click only moves the cursor"
        );
        click(&mut harness, egui::Modifiers::COMMAND);
        let byte = harness.state().2.expect("the link is opened");
        assert!((4..9).contains(&byte), "inside the link text, got {byte}");
    }

    #[test]
    fn text_typed_above_a_rule_keeps_it_a_rule() {
        let found = |text: &str, cursor| {
            blank_line_above_rule(text, &rusty_marko_core::services::highlight(text), cursor)
        };
        assert_eq!(found("test\n\n---\n", 5), Some(5));
        assert_eq!(found("test\n\n---\n", 0), None, "not empty");
        assert_eq!(found("a\n\n--\n", 2), None, "not a rule");
        assert_eq!(found("---\ntest\n\n---\n", 9), None, "closes front matter");

        let mut text = String::from("test\nm\n---\n");
        assert!(keep_rule_apart(&mut text, 5));
        assert_eq!(text, "test\nm\n\n---\n");
        let mut text = String::from("test\n\n---\n");
        assert!(!keep_rule_apart(&mut text, 5), "nothing typed");
    }

    #[test]
    fn typing_between_two_rules_keeps_both() {
        let mut harness = Harness::new_ui_state(
            |ui, (buffer, cache): &mut (Buffer, EditorCache)| {
                if ui.ctx().cumulative_frame_nr() == 0 {
                    theme::install(ui.ctx());
                }
                let request = EditorRequest {
                    focus: true,
                    ..EditorRequest::default()
                };
                show(ui, buffer, cache, request);
            },
            (Buffer::default(), EditorCache::new()),
        );
        harness.run();
        let keys = "Intro\n\n---\ntest\n---\n";
        for character in keys.chars() {
            if character == '\n' {
                harness.key_press(egui::Key::Enter);
            } else {
                harness
                    .input_mut()
                    .events
                    .push(egui::Event::Text(character.to_string()));
            }
            harness.run();
        }
        assert_eq!(harness.state().0.text(), "Intro\n\n---\ntest\n\n---\n");
        // Back up between the rules: the hidden empty line above the second one is skipped,
        // so the cursor lands at the end of `test`. A new line there, and some text.
        harness.key_press(egui::Key::ArrowUp);
        harness.run();
        harness.key_press(egui::Key::ArrowUp);
        harness.run();
        harness.key_press(egui::Key::Enter);
        harness.run();
        harness
            .input_mut()
            .events
            .push(egui::Event::Text("more".into()));
        harness.run();
        assert_eq!(
            harness.state().0.text(),
            "Intro\n\n---\ntest\nmore\n\n---\n"
        );
    }

    #[test]
    fn deleting_the_space_above_a_rule_keeps_it_a_rule() {
        let mut harness = Harness::new_ui_state(
            |ui, (buffer, cache): &mut (Buffer, EditorCache)| {
                if ui.ctx().cumulative_frame_nr() == 0 {
                    theme::install(ui.ctx());
                }
                let request = EditorRequest {
                    focus: true,
                    ..EditorRequest::default()
                };
                show(ui, buffer, cache, request);
            },
            (Buffer::default(), EditorCache::new()),
        );
        harness.run();
        for character in "Ciao\n---\n".chars() {
            if character == '\n' {
                harness.key_press(egui::Key::Enter);
            } else {
                harness
                    .input_mut()
                    .events
                    .push(egui::Event::Text(character.to_string()));
            }
            harness.run();
        }
        assert_eq!(harness.state().0.text(), "Ciao\n\n---\n");
        // Up to the start of the rule's line, and Backspace: the hidden empty line goes.
        harness.key_press(egui::Key::ArrowUp);
        harness.run();
        harness.key_press(egui::Key::Backspace);
        harness.run();
        assert_eq!(
            harness.state().0.text(),
            "Ciao\n---\n",
            "while on the dashes"
        );
        // Leaving the dashes puts it back: the rule stays a rule, Ciao a paragraph.
        harness.key_press(egui::Key::ArrowDown);
        harness.run();
        assert_eq!(harness.state().0.text(), "Ciao\n\n---\n");
    }

    #[test]
    fn enter_after_typed_dashes_makes_a_rule() {
        let mut text = String::from("Ciao\n---\n");
        assert!(dashes_to_rule(&mut text, 5));
        assert_eq!(text, "Ciao\n\n---\n");
        assert!(!dashes_to_rule(&mut text, 6), "already a rule");

        let mut text = String::from("Ciao\n--\n");
        assert!(!dashes_to_rule(&mut text, 5), "two dashes stay");
        assert!(same_line("ab\ncd", 0, 2));
        assert!(!same_line("ab\ncd", 1, 4));
    }

    #[test]
    fn typing_dashes_under_text_then_enter_gives_a_rule() {
        let mut harness = Harness::new_ui_state(
            |ui, (buffer, cache): &mut (Buffer, EditorCache)| {
                if ui.ctx().cumulative_frame_nr() == 0 {
                    // Headings use the app's semibold font.
                    theme::install(ui.ctx());
                }
                let request = EditorRequest {
                    focus: true,
                    ..EditorRequest::default()
                };
                show(ui, buffer, cache, request);
            },
            (Buffer::default(), EditorCache::new()),
        );
        harness.run();
        for character in "Ciao\n---\nx".chars() {
            if character == '\n' {
                harness.key_press(egui::Key::Enter);
            } else {
                harness
                    .input_mut()
                    .events
                    .push(egui::Event::Text(character.to_string()));
            }
            harness.run();
        }
        assert_eq!(harness.state().0.text(), "Ciao\n\n---\nx");
    }

    #[test]
    fn toggling_a_task_flips_its_box() {
        let mut text = String::from("- [ ] a\n- [X] b");
        assert!(toggle_task(&mut text, 3));
        assert_eq!(text, "- [x] a\n- [X] b");
        assert!(toggle_task(&mut text, 11));
        assert_eq!(text, "- [x] a\n- [ ] b");
        assert!(!toggle_task(&mut text, 0), "not a box");
        assert!(!toggle_task(&mut text, 99), "out of range");
    }

    #[test]
    fn byte_offsets_account_for_multibyte_characters() {
        assert_eq!(byte_offset("aè☕b", 0), 0);
        assert_eq!(byte_offset("aè☕b", 2), 3);
        assert_eq!(byte_offset("aè☕b", 3), 6);
        assert_eq!(byte_offset("aè☕b", 99), 7);
    }

    #[test]
    fn tiny_window_never_goes_negative() {
        let (side_gap, width) = column_layout(10.0, None);
        assert!(side_gap >= 0.0 && width >= 0.0);
    }
}
