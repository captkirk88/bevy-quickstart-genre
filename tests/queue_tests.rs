use bevy::prelude::*;
use bevy_genre::core::*;

#[derive(Default, Resource)]
struct Counter(u32);

#[test]
fn action_queue_runs_and_applies_deferred_changes() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.init_resource::<ActionQueue>();
    app.init_resource::<Counter>();

    let actor = app.world_mut().spawn(()).id();

    struct IncAction {
        actor: Entity,
    }

    impl ActionTrait for IncAction {
        fn actor(&self) -> Entity { self.actor }
        fn cost(&self) -> i32 { 0 }
        fn description(&self) -> &str { "Inc" }
        fn system(self) -> ActionSystem {
            ActionSystem::new(move |mut counter: ResMut<Counter>| {
                counter.0 += 1;
            })
        }
    }

    app.world_mut().resource_mut::<ActionQueue>().push(IncAction { actor });
    let mut entry = app.world_mut().resource_mut::<ActionQueue>().pop().unwrap();

    // Run the action synchronously for deterministic test
    entry.run(&mut app.world_mut());

    let cnt = app.world().get_resource::<Counter>().unwrap();
    assert_eq!(cnt.0, 1);
}

#[test]
fn skill_queue_runs_and_applies_deferred_changes() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.init_resource::<SkillQueue>();
    app.init_resource::<Counter>();

    let actor = app.world_mut().spawn(()).id();

    struct IncSkill {
        actor: Entity,
    }

    impl SkillTrait for IncSkill {
        fn actor(&self) -> Entity { self.actor }
        fn cost(&self) -> i32 { 0 }
        fn cooldown(&self) -> f32 { 0.0 }
        fn description(&self) -> &str { "IncSkill" }
        fn system(self) -> SkillSystem {
            SkillSystem::new(move |mut counter: ResMut<Counter>| {
                counter.0 += 1;
            })
        }
    }

    app.world_mut().resource_mut::<SkillQueue>().push(IncSkill { actor });
    let mut entry = app.world_mut().resource_mut::<SkillQueue>().pop().unwrap();

    entry.run(&mut app.world_mut());

    let cnt = app.world().get_resource::<Counter>().unwrap();
    assert_eq!(cnt.0, 1);
}