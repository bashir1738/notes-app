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

#[component]
pub fn App() -> Widget {
    let mut notes = use_signal(|| {
        vec![

        ]
    });
    let mut screen = use_signal(|| Screen::List);
    let mut draft_title = use_signal(String::new);
    let mut draft_body = use_signal(String::new);
    let mut next_id = use_signal(|| 3u64);

    match screen() {
        Screen::List => rsx! {
            <SafeArea>
                <View style={styles.root}>
                    <View style={styles.header}>
                        <Text style={styles.heading}>"Notes"</Text>
                        <GestureDetector on_tap={move |_| screen.set(Screen::New)}>
                            <View style={styles.fab}>
                                <Text style={styles.fab_text}>"+"</Text>
                            </View>
                        </GestureDetector>
                    </View>
                    <Expanded>
                        <FlatList
                            data={notes()}
                            render_item={move |note: &Note, _| {
                                let id = note.id;
                                let title = note.title.clone();
                                let preview: String = note.body.chars().take(60).collect();
                                rsx! {
                                    <GestureDetector key={id} on_tap={move |_| screen.set(Screen::Detail(id))}>
                                        <View style={styles.card}>
                                            <Text style={styles.card_title}>"{title}"</Text>
                                            <Text style={styles.card_preview}>"{preview}"</Text>
                                        </View>
                                    </GestureDetector>
                                }
                            }}
                        />
                    </Expanded>
                </View>
            </SafeArea>
        },

        Screen::New => rsx! {
            <SafeArea>
                <View style={styles.root}>
                    <View style={styles.header}>
                        <GestureDetector on_tap={move |_| {
                            draft_title.set(String::new());
                            draft_body.set(String::new());
                            screen.set(Screen::List);
                        }}>
                            <Text style={styles.nav_btn}>"← Back"</Text>
                        </GestureDetector>
                        <Text style={styles.heading}>"New Note"</Text>
                    </View>
                    <View style={styles.form}>
                        <TextInput
                            value={draft_title()}
                            on_change_text={move |s| draft_title.set(s)}
                            placeholder="Title"
                        />
                        <TextInput
                            value={draft_body()}
                            on_change_text={move |s| draft_body.set(s)}
                            placeholder="Start writing..."
                            number_of_lines={6}
                        />
                        <Button
                            label="Save Note"
                            on_press={move |_| {
                                let title = draft_title();
                                if !title.is_empty() {
                                    let id = next_id();
                                    let body = draft_body();
                                    let mut v = notes();
                                    v.push(Note { id, title, body });
                                    notes.set(v);
                                    next_id.set(id + 1);
                                    draft_title.set(String::new());
                                    draft_body.set(String::new());
                                    screen.set(Screen::List);
                                }
                            }}
                        />
                    </View>
                </View>
            </SafeArea>
        },

        Screen::Detail(id) => {
            let note = notes()
                .into_iter()
                .find(|n| n.id == id)
                .unwrap_or_else(|| Note { id: 0, title: String::new(), body: String::new() });
            let title = note.title.clone();
            let body = note.body.clone();
            rsx! {
                <SafeArea>
                    <View style={styles.root}>
                        <View style={styles.header}>
                            <GestureDetector on_tap={move |_| screen.set(Screen::List)}>
                                <Text style={styles.nav_btn}>"Back"</Text>
                            </GestureDetector>
                            <Text style={styles.heading}>"Note"</Text>
                            <GestureDetector on_tap={move |_| {
                                let mut v = notes();
                                v.retain(|n| n.id != id);
                                notes.set(v);
                                screen.set(Screen::List);
                            }}>
                                <Text style={styles.delete_btn}>"Delete"</Text>
                            </GestureDetector>
                        </View>
                        <View style={styles.detail}>
                            <Text style={styles.detail_title}>"{title}"</Text>
                            <Text style={styles.detail_body}>"{body}"</Text>
                        </View>
                    </View>
                </SafeArea>
            }
        }
    }
}

StyleSheet! {
    styles {
        root: { flex: 1, background_color: Colors::GREY },
        header: {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: 16,
            background_color: Colors::WHITE,
        },
        heading: { font_size: 20, font_weight: FontWeight::BOLD },
        nav_btn: { font_size: 16, padding: 4 },
        delete_btn: { font_size: 16, padding: 4 },
        fab: {
            width: 36,
            height: 36,
            border_radius: 18,
            background_color: Colors::BLACK,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
        },
        fab_text: { font_size: 22, color: Colors::WHITE },
        card: {
            background_color: Colors::WHITE,
            padding: 16,
            margin_bottom: 2,
        },
        card_title: { font_size: 16, font_weight: FontWeight::BOLD },
        card_preview: { font_size: 14, margin_top: 4 },
        form: { padding: 16, gap: 12, flex: 1 },
        detail: { padding: 20, flex: 1, background_color: Colors::WHITE },
        detail_title: { font_size: 24, font_weight: FontWeight::BOLD, margin_bottom: 12 },
        detail_body: { font_size: 16 },
    }
}

#[cfg(target_os = "android")]
nilk_android::export_app!(App);

#[cfg(target_os = "ios")]
nilk_ios::export_app!(App);
