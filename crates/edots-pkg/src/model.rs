//! Core data types shared by backends, runner and UI.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Source {
    Edots,
    App,
    Repo,
    Aur,
    Flatpak,
}

impl Source {
    pub const ALL: [Source; 5] = [Source::Edots, Source::App, Source::Repo, Source::Aur, Source::Flatpak];

    pub fn label(self) -> &'static str {
        match self {
            Source::Edots => "Edots",
            Source::App => "App",
            Source::Repo => "Repo",
            Source::Aur => "AUR",
            Source::Flatpak => "Flatpak",
        }
    }
}

pub type PkgKey = (Source, String);

#[derive(Clone, Debug, PartialEq)]
pub struct Package {
    pub source: Source,
    /// pacman name / Flatpak application id / Edots product id.
    pub id: String,
    /// Human readable name.
    pub name: String,
    pub version: String,
    pub description: String,
    /// Repository or Flatpak remote.
    pub origin: String,
    /// Installed version, if any.
    pub installed: Option<String>,
    /// Version an update would bring.
    pub update_to: Option<String>,
    pub size: Option<String>,
    pub url: Option<String>,
    pub votes: Option<u32>,
    pub category: Option<&'static str>,
}

impl Package {
    pub fn new(source: Source, id: impl Into<String>) -> Self {
        let id = id.into();
        Package {
            source,
            name: id.clone(),
            id,
            version: String::new(),
            description: String::new(),
            origin: String::new(),
            installed: None,
            update_to: None,
            size: None,
            url: None,
            votes: None,
            category: None,
        }
    }

    pub fn key(&self) -> PkgKey {
        (self.source, self.id.clone())
    }

    pub fn is_installed(&self) -> bool {
        self.installed.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Install,
    Remove,
    Update,
}

impl Op {
    pub fn verb(self) -> &'static str {
        match self {
            Op::Install => "Install",
            Op::Remove => "Remove",
            Op::Update => "Update",
        }
    }
}

pub type TaskId = u64;

/// What a task acts on.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Package(Package),
    /// Update every package of one source.
    Everything(Source),
}

#[derive(Clone, Debug)]
pub struct Task {
    pub id: TaskId,
    pub op: Op,
    pub target: Target,
    pub command: Vec<String>,
}

impl Task {
    pub fn title(&self) -> String {
        match &self.target {
            Target::Package(p) => format!("{} {}", self.op.verb(), p.name),
            Target::Everything(s) => format!("Update all ({})", s.label()),
        }
    }
}

#[derive(Clone, Debug)]
pub enum TaskEvent {
    Started(TaskId),
    Log(TaskId, String),
    Progress(TaskId, f32),
    Finished(TaskId, Result<(), String>),
}
