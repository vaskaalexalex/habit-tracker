use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HabitType {
    Sport,
    Steps,
    Coding,
    Reading,
    Journal,
}

impl HabitType {
    pub const ORDER: [HabitType; 5] = [
        HabitType::Sport,
        HabitType::Steps,
        HabitType::Coding,
        HabitType::Reading,
        HabitType::Journal,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sport => "sport",
            Self::Steps => "steps",
            Self::Coding => "coding",
            Self::Reading => "reading",
            Self::Journal => "journal",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Sport => "Спорт",
            Self::Steps => "Шаги",
            Self::Coding => "Кодинг",
            Self::Reading => "Чтение",
            Self::Journal => "Дневник",
        }
    }

    pub fn color_var(self) -> &'static str {
        match self {
            Self::Sport => "var(--color-sport)",
            Self::Steps => "var(--color-steps)",
            Self::Coding => "var(--color-coding)",
            Self::Reading => "var(--color-reading)",
            Self::Journal => "var(--color-journal)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardioType {
    Warmup,
    Run,
    Swim,
    Basketball,
    Walk,
    TableTennis,
}

impl CardioType {
    pub const ORDER: [CardioType; 6] = [
        CardioType::Warmup,
        CardioType::Run,
        CardioType::Swim,
        CardioType::Basketball,
        CardioType::Walk,
        CardioType::TableTennis,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Warmup => "warmup",
            Self::Run => "run",
            Self::Swim => "swim",
            Self::Basketball => "basketball",
            Self::Walk => "walk",
            Self::TableTennis => "table_tennis",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "warmup" => Some(Self::Warmup),
            "run" => Some(Self::Run),
            "swim" => Some(Self::Swim),
            "basketball" => Some(Self::Basketball),
            "walk" => Some(Self::Walk),
            "table_tennis" => Some(Self::TableTennis),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Warmup => "Зарядка",
            Self::Run => "Бег",
            Self::Swim => "Плавание",
            Self::Basketball => "Баскетбол",
            Self::Walk => "Ходьба",
            Self::TableTennis => "Настольный теннис",
        }
    }

    pub fn has_distance(self) -> bool {
        !matches!(self, Self::Warmup | Self::Basketball | Self::TableTennis)
    }

    pub fn default_duration(self) -> u32 {
        match self {
            Self::Warmup => 10,
            Self::TableTennis => 60,
            _ => 30,
        }
    }

    pub fn min_duration(self) -> u32 {
        match self {
            Self::TableTennis => 60,
            _ => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MuscleGroup {
    Chest,
    Back,
    Legs,
    Arms,
    Core,
}

impl MuscleGroup {
    pub const ORDER: [MuscleGroup; 5] = [
        MuscleGroup::Chest,
        MuscleGroup::Back,
        MuscleGroup::Legs,
        MuscleGroup::Arms,
        MuscleGroup::Core,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Chest => "chest",
            Self::Back => "back",
            Self::Legs => "legs",
            Self::Arms => "arms",
            Self::Core => "core",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "chest" => Some(Self::Chest),
            "back" => Some(Self::Back),
            "legs" => Some(Self::Legs),
            "arms" => Some(Self::Arms),
            "core" => Some(Self::Core),
            _ => None,
        }
    }

    pub fn order_index(self) -> usize {
        match self {
            Self::Chest => 0,
            Self::Back => 1,
            Self::Legs => 2,
            Self::Arms => 3,
            Self::Core => 4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Chest => "Грудь",
            Self::Back => "Спина",
            Self::Legs => "Ноги",
            Self::Arms => "Руки",
            Self::Core => "Кор",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}

impl TaskStatus {
    pub const ORDER: [TaskStatus; 3] = [TaskStatus::Todo, TaskStatus::InProgress, TaskStatus::Done];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::Done => "done",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "todo" => Some(Self::Todo),
            "in_progress" => Some(Self::InProgress),
            "done" => Some(Self::Done),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Todo => "К выполнению",
            Self::InProgress => "Выполняется",
            Self::Done => "Выполнено",
        }
    }

    pub fn chip_class(self) -> &'static str {
        match self {
            Self::Todo => "bg-(--color-bg-mute) text-(--color-fg-soft)",
            Self::InProgress => "bg-(--color-accent-soft) text-(--color-accent-text)",
            Self::Done => "bg-(--color-bg-mute) text-(--color-fg-mute)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Low,
    Medium,
    High,
}

impl TaskPriority {
    pub const ORDER: [TaskPriority; 3] = [TaskPriority::High, TaskPriority::Medium, TaskPriority::Low];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Низкий",
            Self::Medium => "Средний",
            Self::High => "Высокий",
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Self::High => 0,
            Self::Medium => 1,
            Self::Low => 2,
        }
    }

    pub fn dot_class(self) -> &'static str {
        match self {
            Self::High => "bg-(--color-accent)",
            Self::Medium => "bg-(--color-fg-soft)",
            Self::Low => "bg-(--color-fg-faint)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HabitCompletion {
    pub id: String,
    pub user_id: String,
    pub habit_type: HabitType,
    pub date: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DailySteps {
    pub id: String,
    pub user_id: String,
    pub date: String,
    pub steps: u32,
    pub target: u32,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepSyncConfig {
    pub user_id: String,
    pub sync_token: String,
    pub daily_target: u32,
    pub user_timezone: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Exercise {
    pub id: String,
    pub user_id: Option<String>,
    pub name: String,
    pub muscle_group: Option<String>,
    pub is_preset: bool,
    pub hidden: bool,
    pub sort_order: Option<i32>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkoutSet {
    pub id: String,
    pub user_id: String,
    pub date: String,
    pub exercise_id: String,
    pub weight: f64,
    pub reps: i32,
    pub set_number: i32,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardioWorkout {
    pub id: String,
    pub user_id: String,
    pub date: String,
    #[serde(rename = "type")]
    pub kind: CardioType,
    pub duration_min: u32,
    pub distance_km: Option<f64>,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: String,
    pub user_id: String,
    pub date: String,
    pub content: String,
    pub mood: Option<i32>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: String,
    pub display_name: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskList {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub sort_order: i32,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub user_id: String,
    pub list_id: Option<String>,
    pub title: String,
    pub notes: String,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub due_date: Option<String>,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Subtask {
    pub id: String,
    pub user_id: String,
    pub task_id: String,
    pub title: String,
    pub done: bool,
    pub sort_order: i32,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: String,
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: String,
    #[serde(default)]
    pub user: Option<AuthUser>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncOp {
    Upsert,
    Delete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncTable {
    HabitCompletions,
    DailySteps,
    Exercises,
    WorkoutSets,
    CardioWorkouts,
    JournalEntries,
    TaskLists,
    Tasks,
    TaskSubtasks,
}

impl SyncTable {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HabitCompletions => "habit_completions",
            Self::DailySteps => "daily_steps",
            Self::Exercises => "exercises",
            Self::WorkoutSets => "workout_sets",
            Self::CardioWorkouts => "cardio_workouts",
            Self::JournalEntries => "journal_entries",
            Self::TaskLists => "task_lists",
            Self::Tasks => "tasks",
            Self::TaskSubtasks => "task_subtasks",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncTask {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
    pub op: SyncOp,
    pub table: SyncTable,
    pub payload: Value,
    pub ts: f64,
    pub attempts: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BackupData {
    #[serde(default)]
    pub habit_completions: Vec<HabitCompletion>,
    #[serde(default)]
    pub daily_steps: Vec<DailySteps>,
    #[serde(default)]
    pub exercises: Vec<Exercise>,
    #[serde(default)]
    pub workout_sets: Vec<WorkoutSet>,
    #[serde(default)]
    pub cardio_workouts: Vec<CardioWorkout>,
    #[serde(default)]
    pub journal_entries: Vec<JournalEntry>,
    #[serde(default)]
    pub task_lists: Vec<TaskList>,
    #[serde(default)]
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub task_subtasks: Vec<Subtask>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupFile {
    pub app: String,
    pub schema_version: u32,
    pub exported_at: String,
    pub data: BackupData,
}

pub const FIXED_CATALOG: [(MuscleGroup, &[&str]); 5] = [
    (
        MuscleGroup::Chest,
        &[
            "Жим в Смите",
            "Жим гантелей лёжа",
            "Жим в тренажёре",
            "Бабочка (тренажёр)",
            "Бабочка (гантели)",
        ],
    ),
    (
        MuscleGroup::Back,
        &["Тяга нижнего блока", "Тяга верхнего блока", "Подтягивания", "Т-гриф"],
    ),
    (
        MuscleGroup::Legs,
        &[
            "Болгарские выпады",
            "Гакк-приседания",
            "Разгибание ног",
            "Сгибание ног сидя",
            "Разведение ног",
            "Жим ногами",
            "Икры стоя",
        ],
    ),
    (
        MuscleGroup::Arms,
        &[
            "Махи в стороны",
            "Жим плечами в тренажере",
            "Жим гантелей сидя",
            "Бицепс с гантелями",
            "Скамья Скотта",
            "Французский жим",
            "Трицепс вниз",
            "Задняя дельта",
        ],
    ),
    (MuscleGroup::Core, &["Скручивания", "Гиперэкстензия"]),
];
