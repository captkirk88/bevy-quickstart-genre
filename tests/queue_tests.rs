use bevy::prelude::*;
use bevy_quickstart_genre::core::*;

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
        fn actor(&self) -> Entity {
            self.actor
        }
        fn cost(&self) -> i32 {
            0
        }
        fn description(&self) -> &str {
            "Inc"
        }
        fn system(self) -> ActionSystem {
            ActionSystem::new(move |mut counter: ResMut<Counter>| {
                counter.0 += 1;
            })
        }
    }

    app.world_mut()
        .resource_mut::<ActionQueue>()
        .push(IncAction { actor });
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
    app.init_resource::<Counter>();

    let actor = app.world_mut().spawn((Skills::default(),)).id();

    struct IncSkill;

    impl SkillTrait for IncSkill {
        fn cost(&self) -> i32 {
            0
        }
        fn cooldown(&self) -> f32 {
            0.0
        }
        fn description(&self) -> &str {
            "IncSkill"
        }
        fn system(&self, _actor: Entity) -> SkillSystem {
            SkillSystem::new(move |mut counter: ResMut<Counter>| {
                counter.0 += 1;
            })
        }
    }

    {
        let mut em = app.world_mut().entity_mut(actor);
        em.get_mut::<Skills>().unwrap().push_temp(IncSkill);
    }

    // Run the process system to execute the one-shot skill
    process_skill_queue_system(app.world_mut());

    let cnt = app.world().get_resource::<Counter>().unwrap();
    assert_eq!(cnt.0, 1);

    // One-shot usage should be removed after execution
    let em = app.world().entity(actor);
    let skills = em.get::<Skills>().unwrap();
    assert_eq!(skills.len(), 0);
}

#[test]
fn persistent_skill_not_removed_after_run() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.init_resource::<Counter>();

    let actor = app.world_mut().spawn((Skills::default(),)).id();

    struct PersistentIncSkill;

    impl SkillTrait for PersistentIncSkill {
        fn cost(&self) -> i32 {
            0
        }
        fn cooldown(&self) -> f32 {
            0.0
        }
        fn description(&self) -> &str {
            "PersistentInc"
        }
        fn system(&self, _actor: Entity) -> SkillSystem {
            SkillSystem::new(move |mut counter: ResMut<Counter>| {
                counter.0 += 1;
            })
        }
    }

    // Add as a persistent ability
    {
        let mut em = app.world_mut().entity_mut(actor);
        em.get_mut::<Skills>().unwrap().push(PersistentIncSkill);
    }

    // Manually construct and run the persistent skill's system (simulating a trigger)
    let skill_sys = {
        let em = app.world().entity(actor);
        let skill_ref = &em.get::<Skills>().unwrap().0[0].skill;
        skill_ref.system(actor)
    };

    // Run the persistent skill's system (helper handles initialization + apply_deferred)
    skill_sys.run_in_world(app.world_mut());

    // Persistent ability remains attached
    let em = app.world().entity(actor);
    let skills = em.get::<Skills>().unwrap();
    assert_eq!(skills.len(), 1);

    // Effect of running the skill applied
    let cnt = app.world().get_resource::<Counter>().unwrap();
    assert_eq!(cnt.0, 1);
}
