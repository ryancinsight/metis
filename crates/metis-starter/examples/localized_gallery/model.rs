//! A closed set of messages. Identity, role and diagnostic text never enter
//! the catalog. Omit the export translation only in the missing-key journey.
use metis_frontend::component::Component;
use metis_ui_lang::{Catalog, Locale, Resolved, format_message};

const EXPORT: &str = "Export selected items to the workspace archive";
const DISMISS: &str = "Dismiss message";
const LANGUAGE: &str = "Switch language";
const HIGH: &str = "High contrast";
const STANDARD: &str = "Standard contrast";
const ERROR: &str = "Select {item} before exporting";
const ITEM: &str = "an item";
pub(super) const HEBREW: &[(&str, &str)] = &[
    (EXPORT, "ייצוא הפריטים שנבחרו לארכיון של סביבת העבודה"),
    (DISMISS, "סגירת ההודעה"),
    (LANGUAGE, "החלפת שפה"),
    (HIGH, "ניגודיות גבוהה"),
    (STANDARD, "ניגודיות רגילה"),
    (ERROR, "יש לבחור {item} לפני הייצוא"),
    (ITEM, "פריט"),
];

pub(super) const SPACE: i32 = 12;
pub(super) const STROKE: i32 = 2;
pub(super) const GAP: i32 = 8;
pub(super) const EM: u32 = 16;

#[derive(Clone, Copy)]
pub(super) struct Theme {
    pub paper: &'static str,
    pub border: &'static str,
    pub focus: &'static str,
    text: &'static str,
    muted: &'static str,
    error: &'static str,
}

const LIGHT: Theme = Theme {
    paper: "#ffffff",
    border: "#94a6bb",
    focus: "#0054b4",
    text: "#182d42",
    muted: "#586373",
    error: "#9e1f2d",
};
const CONTRAST: Theme = Theme {
    paper: "#000000",
    border: "#ffffff",
    focus: "#ffff00",
    text: "#ffffff",
    muted: "#c0c0c0",
    error: "#ffbc80",
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Command {
    Export,
    Dismiss,
    Language,
    Contrast,
}

impl Command {
    pub const ALL: [Self; 4] = [Self::Export, Self::Dismiss, Self::Language, Self::Contrast];

    // Dismiss disables itself. Return focus to the action that raised the error.
    pub const fn focus_after(self) -> Self {
        match self {
            Self::Dismiss => Self::Export,
            _ => self,
        }
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::Export => "export",
            Self::Dismiss => "dismiss",
            Self::Language => "language",
            Self::Contrast => "contrast",
        }
    }
}

pub(super) struct Row {
    pub id: &'static str,
    pub name: String,
    pub lang: Locale,
    pub enabled: bool,
    pub ink: &'static str,
}

impl Row {
    pub fn direction(&self) -> &'static str {
        if self.lang == Locale::SOURCE {
            "ltr"
        } else {
            "rtl"
        }
    }
}

pub(super) struct Panel {
    pub theme: Theme,
    pub controls: [Row; 4],
    pub error: Option<Row>,
    pub missing: Option<&'static str>,
}

pub(super) struct Gallery {
    translations: Catalog,
    locale: Locale,
    high: bool,
    error: bool,
    pub delivery: (usize, Option<Command>),
}

impl Gallery {
    pub fn new(incomplete: bool) -> Self {
        let entries = if incomplete { &HEBREW[1..] } else { HEBREW };
        Self {
            translations: Catalog::new(Locale::parse("he").expect("Hebrew"), entries),
            locale: Locale::SOURCE,
            high: false,
            error: false,
            delivery: (0, None),
        }
    }

    pub fn catalog(&self) -> Catalog {
        if self.locale == Locale::SOURCE {
            Catalog::new(Locale::SOURCE, &[])
        } else {
            self.translations
        }
    }

    fn enabled(&self, command: Command) -> bool {
        command != Command::Dismiss || self.error
    }
}

impl Component for Gallery {
    type Message = Command;
    type View<'a> = Panel;

    fn update(&mut self, command: Command) {
        if !self.enabled(command) {
            return;
        }
        self.delivery = (self.delivery.0 + 1, Some(command));
        match command {
            Command::Export => self.error = true,
            Command::Dismiss => self.error = false,
            Command::Language => {
                self.locale = if self.locale == Locale::SOURCE {
                    self.translations.locale()
                } else {
                    Locale::SOURCE
                }
            }
            Command::Contrast => self.high = !self.high,
        }
    }

    fn view(&self) -> Panel {
        let theme = if self.high { CONTRAST } else { LIGHT };
        let catalog = self.catalog();
        let mut missing = None;
        let mut lookup = |key: &'static str| match catalog.resolve(key) {
            Resolved::Hit(value) => (value, catalog.locale()),
            Resolved::Miss(source) => {
                if catalog.locale() != Locale::SOURCE {
                    tracing::warn!(
                        locale = catalog.locale().tag(),
                        source,
                        "Missing gallery translation"
                    );
                    missing = Some(source);
                }
                (source, Locale::SOURCE)
            }
        };
        let controls = Command::ALL.map(|command| {
            let (name, lang) = lookup(match command {
                Command::Export => EXPORT,
                Command::Dismiss => DISMISS,
                Command::Language => LANGUAGE,
                Command::Contrast => {
                    if self.high {
                        STANDARD
                    } else {
                        HIGH
                    }
                }
            });
            let enabled = self.enabled(command);
            Row {
                id: command.id(),
                name: name.to_owned(),
                lang,
                enabled,
                ink: if enabled { theme.text } else { theme.muted },
            }
        });
        let error = self.error.then(|| {
            let (template, lang) = lookup(ERROR);
            let (item, item_lang) = lookup(ITEM);
            // Never splice a source-language argument into a Hebrew run.
            let (template, item, lang) = if lang == item_lang {
                (template, item, lang)
            } else {
                (ERROR, ITEM, Locale::SOURCE)
            };
            Row {
                id: "error",
                name: format_message(template, &[("item", item)]),
                lang,
                enabled: false,
                ink: theme.error,
            }
        });
        Panel {
            theme,
            controls,
            error,
            missing,
        }
    }
}
