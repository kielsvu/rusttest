#[derive(Clone, Copy)]
pub struct Project {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub technologies: &'static str,
    pub image_url: &'static str,
    pub live_url: Option<&'static str>,
    pub github_url: Option<&'static str>,
    pub key_features: &'static str,
}

pub const empty_project: Project = Project {
    id: "",
    title: "",
    description: "",
    technologies: "",
    image_url: "",
    live_url: None,
    github_url: None,
    key_features: "",
};

pub static project_list: [Project; 5] = [
    Project {
        id: "jhnermusic",
        title: "JhnerMusic",
        description: "A modern music app with a clean Apple Music-inspired interface. Enjoy ad-free listening and download your favorite music for offline playback.",
        technologies: "Kotlin, Jetpack Compose, Android SDK",
        image_url: "/projects/JhnerMusic.jpg",
        ..empty_project
    },
    Project {
        id: "keepj",
        title: "KeepJ",
        description: "A modern password manager with a clean interface and secure vault for storing your accounts. Protect your credentials with PIN authentication and encryption while keeping everything organized and easy to access.",
        technologies: "Kotlin, Jetpack Compose, Android SDK, Room Database, Android Keystore",
        image_url: "/projects/KeepJ.jpg",
        ..empty_project
    },
    Project {
        id: "younggod",
        title: "Young God Worldwide",
        description: "A modern community platform with a clean interface for connecting members, showcasing profiles, and building a strong digital identity. Designed with responsive layouts, smooth animations, and an engaging user experience.",
        technologies: "Next.js, React, TypeScript, Tailwind CSS, Framer Motion, JavaScript",
        image_url: "/projects/ygw.jpg",
        ..empty_project
    },
    Project {
        id: "Nexora",
        title: "Nexora Hub",
        description: "NexoraHub is a Roblox hub with features like Aimbot, ESP and Camera controls. It comes with a clean dark interface with pink accents and easy-to-use settings for customizing the gameplay experience.",
        technologies: "Lua, Luau",
        image_url: "/projects/NexoraHub.jpg",
        ..empty_project
    },
    Project {
        id: "Database",
        title: "Portfolio Database",
        description: "A Supabase PostgreSQL database using PL/pgSQL to manage contact submissions, admin sessions, trusted devices, and security logs, with automated cleanup and Row Level Security.",
        technologies: "PostgreSQL, PL/pgSQL, Supabase",
        image_url: "/projects/database.jpg",
        ..empty_project
    },
];

pub static tech_list: [(&str, &str); 26] = [
    ("React", "react"),
    ("Next.js", "nextjs"),
    ("TypeScript", "typescript"),
    ("JavaScript", "javascript"),
    ("HTML5", "html"),
    ("CSS3", "css"),
    ("Tailwind CSS", "tailwind"),
    ("Node.js", "node"),
    ("Git", "git"),
    ("GitHub", "github"),
    ("TSX", "tsx"),
    ("JSX", "jsx"),
    ("SQL", "sql"),
    ("Lua", "lua"),
    ("C", "c"),
    ("C++", "cpp"),
    ("C#", "csharp"),
    ("PHP", "php"),
    ("Python", "python"),
    ("Java", "java"),
    ("Kotlin", "kotlin"),
    ("Assembly", "assembly"),
    ("Rust", "rust"),
    ("Bash", "bash"),
    ("PL/SQL", "pl/sql"),
    ("T-SQL", "t-sql"),
];
