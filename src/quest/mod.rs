use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use bevy::asset::saver::{AssetSaver, SavedAsset};
use bevy::asset::{AssetLoader, AsyncWriteExt, LoadContext, io::Reader};
use bevy::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::core::Genre;

pub mod reward;
pub use reward::*;

pub mod prelude {
    pub use super::reward::{RegisteredReward, RewardContext, RewardRegistry};
    pub use super::{
        ObjectiveCompletedEvent, QuestAsset, QuestAvailableEvent, QuestCheckContext,
        QuestCheckFailedEvent, QuestCheckerRegistry, QuestCompletedEvent, QuestGenre,
        QuestJournalAsset, QuestObjectiveAsset, QuestPrerequisite, QuestReward, QuestState,
    };
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestObjectiveAsset {
    pub id: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub optional: bool,
    pub checker: String,
    #[serde(default)]
    pub config: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuestPrerequisite {
    CompletedQuest {
        quest_id: String,
    },
    ActiveQuest {
        quest_id: String,
    },
    Checker {
        checker: String,
        #[serde(default)]
        config: serde_json::Value,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestReward {
    pub kind: String,
    #[serde(default)]
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestAssetData {
    pub id: String,
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
    #[serde(default)]
    pub prerequisites: Vec<QuestPrerequisite>,
    #[serde(default)]
    pub objectives: Vec<QuestObjectiveAsset>,
    #[serde(default)]
    pub rewards: Vec<QuestReward>,
}

#[derive(Asset, TypePath, Debug, Clone, Serialize, Deserialize)]
pub struct QuestAsset {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub tags: Vec<String>,
    pub metadata: HashMap<String, String>,
    pub prerequisites: Vec<QuestPrerequisite>,
    pub objectives: Vec<QuestObjectiveAsset>,
    pub rewards: Vec<QuestReward>,
}

impl From<QuestAssetData> for QuestAsset {
    fn from(value: QuestAssetData) -> Self {
        Self {
            id: value.id,
            title: value.title,
            summary: value.summary,
            tags: value.tags,
            metadata: value.metadata,
            prerequisites: value.prerequisites,
            objectives: value.objectives,
            rewards: value.rewards,
        }
    }
}

impl QuestAsset {
    fn required_objectives_complete(&self, state: &QuestState) -> bool {
        self.objectives
            .iter()
            .filter(|objective| !objective.optional)
            .all(|objective| state.is_objective_completed(&self.id, &objective.id))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum QuestStatus {
    Locked,
    Available,
    Active,
    Completed,
}

impl Default for QuestStatus {
    fn default() -> Self {
        QuestStatus::Locked
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestProgress {
    pub status: QuestStatus,
    #[serde(default)]
    pub completed_objectives: HashSet<String>,
}

#[derive(Asset, TypePath, Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestJournalAsset {
    #[serde(default)]
    pub quests: HashMap<String, QuestProgress>,
}

impl QuestJournalAsset {
    pub fn from_state(state: &QuestState) -> Self {
        Self {
            quests: state.quests.clone(),
        }
    }
}

#[derive(Debug, Resource, Default, Clone)]
pub struct QuestState {
    quests: HashMap<String, QuestProgress>,
}

impl QuestState {
    /// Marks a quest as available, allowing it to be activated if prerequisites are met.
    /// This does not auto-activate the quest.
    pub fn set_available(&mut self, quest_id: &str) {
        let progress = self.ensure_progress(quest_id);
        if progress.status != QuestStatus::Completed {
            progress.status = QuestStatus::Available;
        }
    }

    /// Activates a quest only when it is currently available.
    pub fn activate(&mut self, quest_id: &str) -> bool {
        let progress = self.ensure_progress(quest_id);
        if progress.status != QuestStatus::Available {
            return false;
        }
        progress.status = QuestStatus::Active;
        true
    }

    /// Checks if a quest is available or has already been activated.
    pub fn is_available(&self, quest_id: &str) -> bool {
        self.quests
            .get(quest_id)
            .map(|progress| {
                matches!(
                    progress.status,
                    QuestStatus::Available | QuestStatus::Active
                )
            })
            .unwrap_or(false)
    }

    /// Checks if a quest is currently active.
    pub fn is_active(&self, quest_id: &str) -> bool {
        self.quests
            .get(quest_id)
            .map(|progress| progress.status == QuestStatus::Active)
            .unwrap_or(false)
    }

    /// Checks if a quest has been completed.
    pub fn is_completed(&self, quest_id: &str) -> bool {
        self.quests
            .get(quest_id)
            .map(|progress| progress.status == QuestStatus::Completed)
            .unwrap_or(false)
    }

    /// Checks if a specific objective within a quest has been completed.
    pub fn is_objective_completed(&self, quest_id: &str, objective_id: &str) -> bool {
        self.quests
            .get(quest_id)
            .map(|progress| progress.completed_objectives.contains(objective_id))
            .unwrap_or(false)
    }

    /// Applies the progress from a journal asset, allowing external loading of quest states.
    pub fn apply_journal(&mut self, journal: &QuestJournalAsset) {
        self.quests = journal.quests.clone();
    }

    fn ensure_progress(&mut self, quest_id: &str) -> &mut QuestProgress {
        self.quests.entry(quest_id.to_string()).or_default()
    }

    fn mark_objective_completed(&mut self, quest_id: &str, objective_id: &str) -> bool {
        self.ensure_progress(quest_id)
            .completed_objectives
            .insert(objective_id.to_string())
    }

    fn mark_completed(&mut self, quest_id: &str) -> bool {
        let progress = self.ensure_progress(quest_id);
        if progress.status == QuestStatus::Completed {
            return false;
        }
        progress.status = QuestStatus::Completed;
        true
    }
}

#[derive(Debug, Clone)]
pub enum QuestCheckTarget {
    Objective { objective_id: String },
    Prerequisite { prerequisite_index: usize },
}

#[derive(Debug, Clone)]
pub struct QuestCheckContext {
    pub quest_id: String,
    pub target: QuestCheckTarget,
    pub config: serde_json::Value,
}

pub struct QuestCheckSystem(Box<dyn System<In = In<QuestCheckContext>, Out = bool> + Send + Sync>);

impl QuestCheckSystem {
    pub fn new<S, M>(system: S) -> Self
    where
        S: IntoSystem<In<QuestCheckContext>, bool, M> + Send + Sync + 'static,
        M: 'static,
    {
        Self(Box::new(IntoSystem::into_system(system)))
    }
}

type CheckerFactory = Arc<dyn Fn() -> QuestCheckSystem + Send + Sync>;

#[derive(Resource, Default)]
pub struct QuestCheckerRegistry {
    checkers: HashMap<String, CheckerFactory>,
}

impl QuestCheckerRegistry {
    pub fn register_system<S, M>(&mut self, checker_id: impl Into<String>, system: S)
    where
        S: IntoSystem<In<QuestCheckContext>, bool, M> + Send + Sync + Clone + 'static,
        M: 'static,
    {
        let system_factory = system.clone();
        self.checkers.insert(
            checker_id.into(),
            Arc::new(move || QuestCheckSystem::new(system_factory.clone())),
        );
    }

    fn checker(&self, checker_id: &str) -> Option<CheckerFactory> {
        self.checkers.get(checker_id).cloned()
    }
}

#[derive(Debug, Clone, Event)]
pub struct QuestAvailableEvent {
    pub quest_id: String,
}

#[derive(Debug, Clone, Event)]
pub struct ObjectiveCompletedEvent {
    pub quest_id: String,
    pub objective_id: String,
}

#[derive(Debug, Clone, Event)]
pub struct QuestCompletedEvent {
    pub quest_id: String,
}

#[derive(Debug, Clone, Event)]
pub struct QuestCheckFailedEvent {
    pub quest_id: String,
    pub checker_id: String,
}

#[derive(Default)]
pub struct QuestGenre;

impl Genre for QuestGenre {
    fn build(&self, app: &mut App) {
        app.init_asset::<QuestAsset>()
            .init_asset::<QuestJournalAsset>()
            .register_asset_loader(QuestAssetLoader)
            .register_asset_loader(QuestJournalLoader)
            .init_resource::<QuestState>()
            .init_resource::<QuestCheckerRegistry>()
            .init_resource::<reward::RewardRegistry>()
            .add_observer(reward::process_quest_rewards)
            .add_systems(Update, quest_update_system);
    }
}

fn quest_update_system(world: &mut World) {
    let quest_assets = {
        let Some(assets) = world.get_resource::<Assets<QuestAsset>>() else {
            return;
        };

        let mut snapshot = Vec::new();
        for (_, asset) in assets.iter() {
            snapshot.push(asset.clone());
        }
        snapshot
    };

    if quest_assets.is_empty() {
        return;
    }

    world.resource_scope(|world, mut state: Mut<QuestState>| {
        for quest in &quest_assets {
            let available = prerequisites_met(world, &state, quest);
            let was_available = state.is_available(&quest.id);

            if available && !was_available {
                state.set_available(&quest.id);
                world.trigger(QuestAvailableEvent {
                    quest_id: quest.id.clone(),
                });
            }

            if !available || !state.is_active(&quest.id) || state.is_completed(&quest.id) {
                continue;
            }

            for objective in &quest.objectives {
                if state.is_objective_completed(&quest.id, &objective.id) {
                    continue;
                }

                let context = QuestCheckContext {
                    quest_id: quest.id.clone(),
                    target: QuestCheckTarget::Objective {
                        objective_id: objective.id.clone(),
                    },
                    config: objective.config.clone(),
                };

                if evaluate_checker(world, &quest.id, &objective.checker, context) {
                    let changed = state.mark_objective_completed(&quest.id, &objective.id);
                    if changed {
                        world.trigger(ObjectiveCompletedEvent {
                            quest_id: quest.id.clone(),
                            objective_id: objective.id.clone(),
                        });
                    }
                }
            }

            if !state.is_completed(&quest.id) && quest.required_objectives_complete(&state) {
                let changed = state.mark_completed(&quest.id);
                if changed {
                    world.trigger(QuestCompletedEvent {
                        quest_id: quest.id.clone(),
                    });
                }
            }
        }
    });
}

fn prerequisites_met(world: &mut World, state: &QuestState, quest: &QuestAsset) -> bool {
    for (index, prerequisite) in quest.prerequisites.iter().enumerate() {
        let passed = match prerequisite {
            QuestPrerequisite::CompletedQuest { quest_id } => state.is_completed(quest_id),
            QuestPrerequisite::ActiveQuest { quest_id } => state.is_active(quest_id),
            QuestPrerequisite::Checker { checker, config } => evaluate_checker(
                world,
                &quest.id,
                checker,
                QuestCheckContext {
                    quest_id: quest.id.clone(),
                    target: QuestCheckTarget::Prerequisite {
                        prerequisite_index: index,
                    },
                    config: config.clone(),
                },
            ),
        };

        if !passed {
            return false;
        }
    }

    true
}

fn evaluate_checker(
    world: &mut World,
    quest_id: &str,
    checker_id: &str,
    context: QuestCheckContext,
) -> bool {
    let factory = world
        .get_resource::<QuestCheckerRegistry>()
        .and_then(|registry| registry.checker(checker_id));

    let Some(factory) = factory else {
        world.trigger(QuestCheckFailedEvent {
            quest_id: quest_id.to_string(),
            checker_id: checker_id.to_string(),
        });
        return false;
    };

    let QuestCheckSystem(mut system) = factory();
    system.initialize(world);
    let result = system.run(context, world);
    system.apply_deferred(world);
    match result {
        Ok(value) => value,
        Err(_error) => {
            world.trigger(QuestCheckFailedEvent {
                quest_id: quest_id.to_string(),
                checker_id: checker_id.to_string(),
            });
            false
        }
    }
}

#[derive(Debug)]
pub enum QuestAssetIoError {
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl Display for QuestAssetIoError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "I/O error while processing quest asset: {error}"),
            Self::Json(error) => write!(f, "JSON error while processing quest asset: {error}"),
        }
    }
}

impl Error for QuestAssetIoError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
        }
    }
}

impl From<std::io::Error> for QuestAssetIoError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for QuestAssetIoError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

#[derive(Default, TypePath)]
pub struct QuestAssetLoader;

impl AssetLoader for QuestAssetLoader {
    type Asset = QuestAsset;
    type Settings = ();
    type Error = QuestAssetIoError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &Self::Settings,
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        load_json_asset::<QuestAsset>(&bytes)
    }

    fn extensions(&self) -> &[&str] {
        &["quest"]
    }
}

#[derive(Default, TypePath)]
pub struct QuestJournalLoader;

impl AssetLoader for QuestJournalLoader {
    type Asset = QuestJournalAsset;
    type Settings = ();
    type Error = QuestAssetIoError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &Self::Settings,
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        load_json_asset::<QuestJournalAsset>(&bytes)
    }

    fn extensions(&self) -> &[&str] {
        &["questjournal"]
    }
}

#[derive(Default, TypePath)]
pub struct QuestAssetSaver;

impl AssetSaver for QuestAssetSaver {
    type Asset = QuestAsset;
    type Settings = ();
    type OutputLoader = QuestAssetLoader;
    type Error = QuestAssetIoError;

    async fn save(
        &self,
        writer: &mut (dyn bevy::tasks::futures_lite::AsyncWrite + Sync + Unpin + Send + 'static),
        asset: SavedAsset<'_, Self::Asset>,
        _settings: &Self::Settings,
    ) -> Result<(), Self::Error> {
        let bytes = save_json_asset(asset.get())?;
        writer.write_all(&bytes).await?;
        writer.flush().await?;
        Ok(())
    }
}

#[derive(Default, TypePath)]
pub struct QuestJournalSaver;

impl AssetSaver for QuestJournalSaver {
    type Asset = QuestJournalAsset;
    type Settings = ();
    type OutputLoader = QuestJournalLoader;
    type Error = QuestAssetIoError;

    async fn save(
        &self,
        writer: &mut (dyn bevy::tasks::futures_lite::AsyncWrite + Sync + Unpin + Send + 'static),
        asset: SavedAsset<'_, Self::Asset>,
        _settings: &Self::Settings,
    ) -> Result<(), Self::Error> {
        let bytes = save_json_asset(asset.get())?;
        writer.write_all(&bytes).await?;
        writer.flush().await?;
        Ok(())
    }
}

fn load_json_asset<T>(bytes: &[u8]) -> Result<T, QuestAssetIoError>
where
    T: DeserializeOwned,
{
    Ok(serde_json::from_slice(bytes)?)
}

fn save_json_asset<T>(asset: &T) -> Result<Vec<u8>, QuestAssetIoError>
where
    T: Serialize,
{
    Ok(serde_json::to_vec_pretty(asset)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GenrePlugin;

    fn sample_quest() -> QuestAsset {
        QuestAsset {
            id: "intro".to_string(),
            title: "Introduction".to_string(),
            summary: "Finish the opening task".to_string(),
            tags: vec!["story".to_string()],
            metadata: HashMap::from([(String::from("chapter"), String::from("1"))]),
            prerequisites: vec![QuestPrerequisite::Checker {
                checker: "always_true".to_string(),
                config: serde_json::json!({"gate": true}),
            }],
            objectives: vec![
                QuestObjectiveAsset {
                    id: "talk".to_string(),
                    title: "Talk".to_string(),
                    description: "Talk to the elder".to_string(),
                    optional: false,
                    checker: "always_true".to_string(),
                    config: serde_json::json!({"step": "talk"}),
                },
                QuestObjectiveAsset {
                    id: "loot".to_string(),
                    title: "Loot".to_string(),
                    description: "Open the nearby chest".to_string(),
                    optional: true,
                    checker: "always_false".to_string(),
                    config: serde_json::json!({"step": "loot"}),
                },
            ],
            rewards: vec![QuestReward {
                kind: "currency".to_string(),
                payload: serde_json::json!({"gold": 25}),
            }],
        }
    }

    #[test]
    fn quest_asset_json_round_trip() {
        let quest = sample_quest();
        let bytes = save_json_asset(&quest).expect("quest asset should serialize to JSON bytes");
        let decoded = load_json_asset::<QuestAsset>(&bytes)
            .expect("quest asset should deserialize from JSON bytes");

        assert_eq!(decoded.id, quest.id);
        assert_eq!(decoded.objectives.len(), 2);
        assert_eq!(decoded.rewards.len(), 1);
    }

    #[test]
    fn quest_journal_saver_writes_json() {
        let journal = QuestJournalAsset {
            quests: HashMap::from([(
                String::from("intro"),
                QuestProgress {
                    status: QuestStatus::Completed,
                    completed_objectives: HashSet::from([String::from("talk")]),
                },
            )]),
        };
        let bytes =
            save_json_asset(&journal).expect("quest journal should serialize to JSON bytes");
        let decoded = load_json_asset::<QuestJournalAsset>(&bytes)
            .expect("quest journal bytes should deserialize as JSON");
        let progress = decoded
            .quests
            .get("intro")
            .expect("saved journal should contain intro progress");
        assert!(progress.status == QuestStatus::Completed);
    }

    #[test]
    fn quest_progression_ignores_optional_objectives() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(bevy::asset::AssetPlugin::default());
        app.add_plugins(GenrePlugin(QuestGenre));

        app.world_mut()
            .resource_mut::<QuestCheckerRegistry>()
            .register_system("always_true", |_: In<QuestCheckContext>| true);
        app.world_mut()
            .resource_mut::<QuestCheckerRegistry>()
            .register_system("always_false", |_: In<QuestCheckContext>| false);

        let quest = sample_quest();
        app.world_mut()
            .resource_mut::<Assets<QuestAsset>>()
            .add(quest);

        app.update();

        {
            let mut quest_state = app.world_mut().resource_mut::<QuestState>();
            assert!(quest_state.activate("intro"));
        }

        app.update();

        let state = app
            .world()
            .get_resource::<QuestState>()
            .expect("quest state should exist");
        assert!(state.is_available("intro"));
        assert!(state.is_completed("intro"));
        assert!(state.is_objective_completed("intro", "talk"));
        assert!(!state.is_objective_completed("intro", "loot"));
        assert!(!state.is_active("intro"));
    }

    #[test]
    fn unknown_checker_emits_failure_event() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(bevy::asset::AssetPlugin::default());
        app.add_plugins(GenrePlugin(QuestGenre));

        #[derive(Resource, Default)]
        struct FailureCount(usize);

        app.init_resource::<FailureCount>();
        app.add_observer(
            |_event: On<QuestCheckFailedEvent>, mut count: ResMut<FailureCount>| {
                count.0 += 1;
            },
        );

        app.world_mut()
            .resource_mut::<Assets<QuestAsset>>()
            .add(QuestAsset {
                id: "broken".to_string(),
                title: "Broken".to_string(),
                summary: "Uses a missing checker".to_string(),
                tags: Vec::new(),
                metadata: HashMap::new(),
                prerequisites: Vec::new(),
                objectives: vec![QuestObjectiveAsset {
                    id: "missing".to_string(),
                    title: "Missing".to_string(),
                    description: "Fails to evaluate".to_string(),
                    optional: false,
                    checker: "missing".to_string(),
                    config: serde_json::Value::Null,
                }],
                rewards: Vec::new(),
            });

        {
            let mut state = app.world_mut().resource_mut::<QuestState>();
            state.set_available("broken");
            let activated = state.activate("broken");
            assert!(activated);
        }

        app.update();

        let failures = app
            .world()
            .get_resource::<FailureCount>()
            .expect("failure counter should exist");
        assert!(failures.0 >= 1);
    }
}
