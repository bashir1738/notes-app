use nilk::prelude::*;

#[derive(Clone, PartialEq)]
struct Note {
    id: u64,
    title: String,
    body: String,
}

#[derive(Clone, PartialEq)]
enum Screen {
    List,
    New,
    Detail(u64),
}

const BG: Color = Color::new(0xFFF2_F2F7);
const BLUE: Color = Color::new(0xFF00_7AFF);
const DARK: Color = Color::new(0xFF1C_1C1E);
const MID: Color = Color::new(0xFF63_6366);

fn word_count(body: &str) -> String {
    let w = body.split_whitespace().count();
    let c = body.chars().count();
    format!("{w} words · {c} chars")
}

fn preview(body: &str) -> String {
    let t = body.trim();
    if t.is_empty() {
        return "No additional text".into();
    }
    let mut chars = t.chars();
    let s: String = chars.by_ref().take(80).collect();
    if chars.next().is_some() { format!("{s}…") } else { s }
}

#[component]
pub fn App() -> Widget {
    let notes = use_signal(|| {
        vec![

            Note {
                id: 1,
                title: "Book recommendations".into(),
                body: "Thinking Fast and Slow, The Pragmatic Programmer, Atomic Habits.".into(),
            },
            Note {
                id: 2,
                title: "Ideas".into(),
                body: "Build a habit tracker app. Learn Rust. Try the nilk framework.".into(),
            },
        ]
    });
    let screen = use_signal(|| Screen::List);
    let query = use_signal(String::new);
    let draft_title = use_signal(String::new);
    let draft_body = use_signal(String::new);
    let next_id = use_signal(|| 4u64);

    match screen() {
        // ── List ─────────────────────────────────────────────────────────
        Screen::List => {
            let all = notes();
            let q = query().to_lowercase();
            let filtered: Vec<Note> = if q.trim().is_empty() {
                all.clone()
            } else {
                all.iter()
                    .filter(|n| {
                        n.title.to_lowercase().contains(&q)
                            || n.body.to_lowercase().contains(&q)
                    })
                    .cloned()
                    .collect()
            };
            let count = all.len();
            let count_label = if count == 1 { "1 note".to_string() } else { format!("{count} notes") };
            let has_query = !query().trim().is_empty();

            rsx! {
                <SafeArea>
                    <View style={styles.root}>
                        <View style={styles.list_header}>
                            <View>
                                <Text style={styles.app_title}>"Notes"</Text>
                                <Text style={styles.app_sub}>"{count_label}"</Text>
                            </View>
                            <GestureDetector on_tap={move |_| {
                                draft_title.set(String::new());
                                draft_body.set(String::new());
                                screen.set(Screen::New);
                            }}>
                                <View style={styles.fab}>
                                    <Text style={styles.fab_icon}>"+"</Text>
                                </View>
                            </GestureDetector>
                        </View>

                        <View style={styles.search_row}>
                            <View style={styles.search_field}>
                                <TextInput
                                    value={query()}
                                    on_change_text={move |s| query.set(s)}
                                    placeholder="Search notes…"
                                />
                            </View>
                            {if has_query {
                                rsx! {
                                    <GestureDetector on_tap={move |_| query.set(String::new())}>
                                        <View style={styles.clear_btn}>
                                            <Text style={styles.clear_text}>"Clear"</Text>
                                        </View>
                                    </GestureDetector>
                                }
                            } else {
                                rsx! { <View /> }
                            }}
                        </View>

                        <Expanded>
                            {if filtered.is_empty() {
                                rsx! {
                                    <View style={styles.empty}>
                                        <Text style={styles.empty_title}>
                                            {if all.is_empty() { "No notes yet" } else { "No results" }}
                                        </Text>
                                        <Text style={styles.empty_hint}>
                                            {if all.is_empty() { "Tap + to write your first note" } else { "Try a different search term" }}
                                        </Text>
                                    </View>
                                }
                            } else {
                                rsx! {
                                    <View style={styles.list_body}>
                                        <FlatList
                                            data={filtered}
                                            render_item={move |note: &Note, _| {
                                                let id = note.id;
                                                let title = note.title.clone();
                                                let prev = preview(&note.body);
                                                rsx! {
                                                    <GestureDetector key={id} on_tap={move |_| screen.set(Screen::Detail(id))}>
                                                        <View style={styles.card}>
                                                            <View style={styles.card_row}>
                                                                <Text style={styles.card_title}>"{title}"</Text>
                                                                <Text style={styles.card_arrow}>"›"</Text>
                                                            </View>
                                                            <Text style={styles.card_preview}>"{prev}"</Text>
                                                        </View>
                                                    </GestureDetector>
                                                }
                                            }}
                                        />
                                    </View>
                                }
                            }}
                        </Expanded>
                    </View>
                </SafeArea>
            }
        }

        // ── New note ─────────────────────────────────────────────────────
        Screen::New => rsx! {
            <SafeArea>
                <View style={styles.root}>
                    <View style={styles.nav_bar}>
                        <GestureDetector on_tap={move |_| {
                            draft_title.set(String::new());
                            draft_body.set(String::new());
                            screen.set(Screen::List);
                        }}>
                            <Text style={styles.nav_cancel}>"Cancel"</Text>
                        </GestureDetector>
                        <Text style={styles.nav_title}>"New Note"</Text>
                        <View style={styles.nav_spacer} />
                    </View>

                    <View style={styles.editor}>
                        <TextInput
                            value={draft_title()}
                            on_change_text={move |s| draft_title.set(s)}
                            placeholder="Title"
                        />
                        <View style={styles.divider} />
                        <TextInput
                            value={draft_body()}
                            on_change_text={move |s| draft_body.set(s)}
                            placeholder="Write your note…"
                            number_of_lines={10}
                        />
                    </View>

                    <View style={styles.footer}>
                        <GestureDetector on_tap={move |_| {
                            let title = draft_title().trim().to_string();
                            if !title.is_empty() {
                                let id = next_id();
                                let body = draft_body();
                                let mut v = notes();
                                v.insert(0, Note { id, title, body });
                                notes.set(v);
                                next_id.set(id + 1);
                                draft_title.set(String::new());
                                draft_body.set(String::new());
                                screen.set(Screen::List);
                            }
                        }}>
                            <View style={styles.btn_primary}>
                                <Text style={styles.btn_primary_text}>"Save Note"</Text>
                            </View>
                        </GestureDetector>
                    </View>
                </View>
            </SafeArea>
        },

        // ── Detail ───────────────────────────────────────────────────────
        Screen::Detail(id) => {
            let note = notes()
                .into_iter()
                .find(|n| n.id == id)
                .unwrap_or_else(|| Note { id: 0, title: String::new(), body: String::new() });
            let title = note.title.clone();
            let body = note.body.clone();
            let stats = word_count(&body);

            rsx! {
                <SafeArea>
                    <View style={styles.root}>
                        <View style={styles.nav_bar}>
                            <GestureDetector on_tap={move |_| screen.set(Screen::List)}>
                                <Text style={styles.nav_cancel}>"‹ Notes"</Text>
                            </GestureDetector>
                            <Text style={styles.nav_title}>"Note"</Text>
                            <View style={styles.nav_spacer} />
                        </View>

                        <Expanded>
                            <View style={styles.detail}>
                                <Text style={styles.detail_title}>"{title}"</Text>
                                <Text style={styles.detail_meta}>"{stats}"</Text>
                                <View style={styles.divider} />
                                <Text style={styles.detail_body}>"{body}"</Text>
                            </View>
                        </Expanded>

                        <View style={styles.footer}>
                            <GestureDetector on_tap={move |_| {
                                let mut v = notes();
                                v.retain(|n| n.id != id);
                                notes.set(v);
                                screen.set(Screen::List);
                            }}>
                                <View style={styles.btn_delete}>
                                    <Text style={styles.btn_delete_text}>"Delete Note"</Text>
                                </View>
                            </GestureDetector>
                        </View>
                    </View>
                </SafeArea>
            }
        }
    }
}

StyleSheet! {
    styles {
        root: { flex: 1, background_color: BG },

        // List header
        list_header: {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: 20,
            background_color: Colors::WHITE,
        },
        app_title: { font_size: 32, font_weight: FontWeight::BOLD, color: DARK },
        app_sub: { font_size: 13, color: MID, margin_top: 2 },

        // FAB
        fab: {
            width: 44,
            height: 44,
            border_radius: 22,
            background_color: BLUE,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
        },
        fab_icon: { font_size: 28, color: Colors::WHITE },

        // Search
        search_row: {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            padding: 12,
            gap: 8,
            background_color: Colors::WHITE,
        },
        search_field: { flex: 1 },
        clear_btn: {
            padding: 8,
            border_radius: 8,
            background_color: BG,
        },
        clear_text: { font_size: 14, color: BLUE },

        // Cards
        list_body: { flex: 1, padding: 12 },
        card: {
            background_color: Colors::WHITE,
            padding: 16,
            margin_bottom: 10,
            border_radius: 14,
        },
        card_row: {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
        },
        card_title: { font_size: 17, font_weight: FontWeight::BOLD, color: DARK },
        card_arrow: { font_size: 20, color: MID },
        card_preview: { font_size: 14, color: MID, margin_top: 5 },

        // Empty state
        empty: {
            flex: 1,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
        },
        empty_title: { font_size: 20, font_weight: FontWeight::BOLD, color: DARK },
        empty_hint: { font_size: 15, color: MID, margin_top: 8 },

        // Nav bar
        nav_bar: {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: 16,
            background_color: Colors::WHITE,
        },
        nav_cancel: { font_size: 17, color: BLUE },
        nav_title: { font_size: 17, font_weight: FontWeight::BOLD, color: DARK },
        nav_spacer: { width: 60 },

        // Editor
        editor: {
            flex: 1,
            padding: 20,
            gap: 16,
            background_color: Colors::WHITE,
        },
        divider: { height: 1, background_color: BG },

        // Detail
        detail: {
            flex: 1,
            padding: 24,
            background_color: Colors::WHITE,
        },
        detail_title: { font_size: 26, font_weight: FontWeight::BOLD, color: DARK, margin_bottom: 6 },
        detail_meta: { font_size: 13, color: MID },
        detail_body: { font_size: 16, color: DARK },

        // Footer buttons
        footer: { padding: 16, background_color: Colors::WHITE, align_items: AlignItems::Stretch },
        btn_primary: {
            height: 60,
            border_radius: 14,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
        },
        btn_primary_text: { font_size: 16, font_weight: FontWeight::BOLD, color: Colors::WHITE },
        btn_delete: {
            height: 60,
            border_radius: 14,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
        },
        btn_delete_text: { font_size: 16, font_weight: FontWeight::BOLD, color: MID },
    }
}

#[cfg(target_os = "android")]
nilk_android::export_app!(App);

#[cfg(target_os = "ios")]
nilk_ios::export_app!(App);
