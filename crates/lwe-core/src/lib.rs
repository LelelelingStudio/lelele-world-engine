//! The first executable, headless runtime primitives for Lelele World Engine.
//! Copyright (c) 2026 Leleleling Studio. Licensed under Apache-2.0.

mod component;
mod event;
mod schedule;
mod world;

pub use component::{ComponentEntry, ComponentRegistry, ComponentSchema};
pub use event::{
    Event, EventProcessError, EventProcessReport, EventQueue, EventQueueError, EventQueueSnapshot,
    EventRegistry, EventRegistryError,
};
pub use schedule::{SystemAccess, SystemContext, SystemError, SystemRunReport, SystemSchedule};
pub use world::{EntityId, TickError, TickReport, World, WorldError, WorldSnapshot};

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Position {
        x: i32,
        y: i32,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Health(u32);

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Velocity(i32);

    #[derive(Debug, Clone, Serialize, Deserialize)]
    struct PositionShift {
        entity: EntityId,
        dx: i32,
        dy: i32,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    struct ChainEvent {
        remaining: u8,
    }

    #[test]
    fn world_lifecycle_entities_and_ticks() {
        let mut world = World::new(42);
        world.start().unwrap();
        let first = world.create_entity().unwrap();
        let second = world.create_entity().unwrap();
        assert_eq!(first, EntityId(1));
        assert_eq!(second, EntityId(2));
        world.advance(3).unwrap();
        assert_eq!(world.tick(), 3);
        world.pause().unwrap();
        assert!(world.advance(1).is_err());
        world.resume().unwrap();
        world.stop().unwrap();
    }

    #[test]
    fn snapshot_restores_allocator_and_tick() {
        let mut world = World::new(7);
        world.start().unwrap();
        world.create_entity().unwrap();
        world.advance(5).unwrap();
        let snapshot = world.snapshot().unwrap();
        let restored = World::from_snapshot(snapshot, &world.component_registry()).unwrap();
        assert_eq!(restored.tick(), 5);
        assert_eq!(restored.next_entity_id(), 2);
    }

    #[test]
    fn component_schema_attach_read_update_remove_and_query() {
        let mut world = World::new(11);
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        world
            .register_component_schema::<Health>("example.health", 1)
            .unwrap();
        world.start().unwrap();

        let first = world.create_entity().unwrap();
        let second = world.create_entity().unwrap();
        world
            .attach_component(first, "example.position", &Position { x: 2, y: 4 })
            .unwrap();
        world
            .attach_component(first, "example.health", &Health(100))
            .unwrap();
        world
            .attach_component(second, "example.position", &Position { x: 8, y: 9 })
            .unwrap();

        let position: Position = world
            .get_component(first, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(position, Position { x: 2, y: 4 });
        world
            .update_component(first, "example.position", &Position { x: 3, y: 5 })
            .unwrap();
        let updated: Position = world
            .get_component(first, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(updated, Position { x: 3, y: 5 });

        assert_eq!(
            world.entities_with_component("example.position").unwrap(),
            vec![first, second]
        );
        assert_eq!(world.component_count(), 3);
        assert!(world
            .remove_component::<Health>(first, "example.health")
            .unwrap());
        assert!(!world
            .remove_component::<Health>(first, "example.health")
            .unwrap());
        assert_eq!(world.component_count(), 2);
    }

    #[test]
    fn component_operations_reject_invalid_targets_and_schema_changes() {
        let mut world = World::new(12);
        assert!(world.register_component_schema::<Position>("", 1).is_err());
        assert!(world
            .register_component_schema::<Position>("example.position", 0)
            .is_err());
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        assert!(world
            .register_component_schema::<Position>("example.position.alias", 1)
            .is_err());
        assert!(world
            .register_component_schema::<Position>("example.position", 2)
            .is_err());
        world.start().unwrap();
        let entity = world.create_entity().unwrap();
        assert!(world
            .attach_component(entity, "example.position", &Health(10))
            .is_err());
        assert!(world
            .attach_component(entity, "missing.schema", &Position { x: 0, y: 0 })
            .is_err());
        assert!(world
            .attach_component(EntityId(999), "example.position", &Position { x: 0, y: 0 })
            .is_err());
        world
            .attach_component(entity, "example.position", &Position { x: 0, y: 0 })
            .unwrap();
        assert!(world
            .attach_component(entity, "example.position", &Position { x: 1, y: 1 })
            .is_err());
        assert!(world
            .update_component(EntityId(999), "example.position", &Position { x: 1, y: 1 })
            .is_err());
    }

    #[test]
    fn unified_tick_runs_events_before_systems() {
        let mut world = World::new(30);
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        world
            .register_component_schema::<Velocity>("example.velocity", 1)
            .unwrap();
        world.start().unwrap();
        let entity = world.create_entity().unwrap();
        world
            .attach_component(entity, "example.position", &Position { x: 0, y: 0 })
            .unwrap();
        world
            .attach_component(entity, "example.velocity", &Velocity(1))
            .unwrap();

        let mut systems = SystemSchedule::new();
        systems
            .add_system(
                "movement",
                0,
                SystemAccess::default()
                    .read("example.velocity")
                    .write("example.position"),
                |context| {
                    context.for_each2_mut::<Position, Velocity, _>(
                        "example.position",
                        "example.velocity",
                        |_, position, velocity| {
                            position.x += velocity.0;
                        },
                    )
                },
            )
            .unwrap();

        let mut events = EventRegistry::new();
        events
            .register::<PositionShift, _>("example.position.shift", 1, |world, event| {
                let mut position: Position = world
                    .get_component(event.entity, "example.position")?
                    .ok_or(WorldError::MissingComponent {
                        entity: event.entity,
                        schema_id: "example.position".into(),
                    })?;
                position.x += event.dx;
                world.update_component(event.entity, "example.position", &position)
            })
            .unwrap();
        world
            .schedule_event(
                2,
                0,
                "example.position.shift",
                1,
                &PositionShift {
                    entity,
                    dx: 10,
                    dy: 0,
                },
            )
            .unwrap();

        let reports = world.run_ticks(3, &mut systems, &mut events, 10).unwrap();
        assert_eq!(reports.len(), 3);
        assert_eq!(reports[0].tick, 1);
        assert!(reports[0].processed_event_sequences.is_empty());
        assert_eq!(reports[1].tick, 2);
        assert_eq!(reports[1].processed_event_sequences, vec![0]);
        assert_eq!(reports[2].tick, 3);
        assert_eq!(reports[2].executed_systems, vec!["movement"]);
        let position: Position = world
            .get_component(entity, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(position.x, 13);
    }

    #[test]
    fn sequential_schedule_runs_by_order_then_registration_sequence() {
        let mut world = World::new(16);
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        world
            .register_component_schema::<Velocity>("example.velocity", 1)
            .unwrap();
        world.start().unwrap();
        let entity = world.create_entity().unwrap();
        world
            .attach_component(entity, "example.position", &Position { x: 0, y: 0 })
            .unwrap();
        world
            .attach_component(entity, "example.velocity", &Velocity(4))
            .unwrap();

        let mut schedule = SystemSchedule::new();
        schedule
            .add_system("late-a", 10, SystemAccess::default(), |_| Ok(()))
            .unwrap();
        schedule
            .add_system(
                "movement",
                0,
                SystemAccess::default()
                    .read("example.velocity")
                    .write("example.position"),
                |world| {
                    world.for_each2_mut::<Position, Velocity, _>(
                        "example.position",
                        "example.velocity",
                        |_, position, velocity| {
                            position.x += velocity.0;
                        },
                    )
                },
            )
            .unwrap();
        schedule
            .add_system("late-b", 10, SystemAccess::default(), |_| Ok(()))
            .unwrap();

        let report = schedule.run(&mut world).unwrap();
        assert_eq!(
            report.executed_systems,
            vec!["movement", "late-a", "late-b"]
        );
        let position: Position = world
            .get_component(entity, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(position.x, 4);
    }

    #[test]
    fn schedule_stops_on_failure_and_reports_completed_systems() {
        let mut world = World::new(17);
        world.start().unwrap();
        let mut schedule = SystemSchedule::new();
        schedule
            .add_system("first", 0, SystemAccess::default(), |_| Ok(()))
            .unwrap();
        schedule
            .add_system("failure", 1, SystemAccess::default(), |_| {
                Err(WorldError::TickOverflow)
            })
            .unwrap();
        schedule
            .add_system("must-not-run", 2, SystemAccess::default(), |_| Ok(()))
            .unwrap();

        let error = schedule.run(&mut world).unwrap_err();
        assert_eq!(
            error,
            SystemError::ExecutionFailed {
                system: "failure".into(),
                completed_systems: vec!["first".into()],
                source: WorldError::TickOverflow,
            }
        );
    }

    #[test]
    fn schedule_rejects_invalid_access_and_duplicate_names() {
        let mut schedule = SystemSchedule::new();
        let conflict = SystemAccess::default()
            .read("example.position")
            .write("example.position");
        assert_eq!(
            schedule.add_system("invalid", 0, conflict, |_| Ok(())),
            Err(SystemError::ReadWriteConflict("example.position".into()))
        );
        schedule
            .add_system("unique", 0, SystemAccess::default(), |_| Ok(()))
            .unwrap();
        assert_eq!(
            schedule.add_system("unique", 1, SystemAccess::default(), |_| Ok(())),
            Err(SystemError::DuplicateSystemName("unique".into()))
        );
    }

    #[test]
    fn event_processing_uses_tick_priority_and_sequence_order() {
        let mut world = World::new(21);
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        world.start().unwrap();
        let entity = world.create_entity().unwrap();
        world
            .attach_component(entity, "example.position", &Position { x: 0, y: 0 })
            .unwrap();

        let mut events = EventRegistry::new();
        events
            .register::<PositionShift, _>("example.position.shift", 1, |world, event| {
                let mut position: Position = world
                    .get_component(event.entity, "example.position")?
                    .ok_or(WorldError::MissingComponent {
                        entity: event.entity,
                        schema_id: "example.position".into(),
                    })?;
                position.x += event.dx;
                position.y += event.dy;
                world.update_component(event.entity, "example.position", &position)
            })
            .unwrap();

        world
            .schedule_event(
                1,
                0,
                "example.position.shift",
                1,
                &PositionShift {
                    entity,
                    dx: 1,
                    dy: 0,
                },
            )
            .unwrap();
        world
            .schedule_event(
                1,
                10,
                "example.position.shift",
                1,
                &PositionShift {
                    entity,
                    dx: 10,
                    dy: 0,
                },
            )
            .unwrap();

        let reports = world.advance_with_events(1, &mut events, 10).unwrap();
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].tick, 1);
        assert_eq!(reports[0].processed_sequences, vec![1, 0]);
        let position: Position = world
            .get_component(entity, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(position.x, 11);
    }

    #[test]
    fn same_tick_events_are_processed_with_a_hard_budget() {
        let mut world = World::new(22);
        world.start().unwrap();
        let mut events = EventRegistry::new();
        events
            .register::<ChainEvent, _>("example.chain", 1, |world, event| {
                if event.remaining > 0 {
                    world.schedule_event(
                        world.tick(),
                        0,
                        "example.chain",
                        1,
                        &ChainEvent {
                            remaining: event.remaining - 1,
                        },
                    )?;
                }
                Ok(())
            })
            .unwrap();
        world
            .schedule_event(1, 0, "example.chain", 1, &ChainEvent { remaining: 3 })
            .unwrap();

        let error = world.advance_with_events(1, &mut events, 2).unwrap_err();
        assert_eq!(
            error,
            EventProcessError::BudgetExceeded {
                tick: 1,
                limit: 2,
                processed_sequences: vec![0, 1],
            }
        );
        assert_eq!(world.pending_event_count(), 1);

        let remaining = events.process_due(&mut world, 10).unwrap();
        assert_eq!(remaining.processed_sequences, vec![2, 3]);
        assert_eq!(world.pending_event_count(), 0);
    }

    #[test]
    fn unknown_event_handler_keeps_event_queued_for_later_registration() {
        let mut world = World::new(23);
        world.start().unwrap();
        world
            .schedule_event(1, 0, "example.later", 1, &42_u32)
            .unwrap();

        let mut events = EventRegistry::new();
        assert!(matches!(
            world.advance_with_events(1, &mut events, 10),
            Err(EventProcessError::UnknownHandler { sequence: 0, .. })
        ));
        assert_eq!(world.pending_event_count(), 1);

        events
            .register::<u32, _>("example.later", 1, |_, _| Ok(()))
            .unwrap();
        let report = events.process_due(&mut world, 10).unwrap();
        assert_eq!(report.processed_sequences, vec![0]);
        assert_eq!(world.pending_event_count(), 0);
    }

    #[test]
    fn failed_event_handler_consumes_event_and_reports_failure() {
        let mut world = World::new(24);
        world.start().unwrap();
        let mut events = EventRegistry::new();
        events
            .register::<u32, _>("example.failure", 1, |_, _| Err(WorldError::TickOverflow))
            .unwrap();
        world
            .schedule_event(1, 0, "example.failure", 1, &7_u32)
            .unwrap();

        assert!(matches!(
            world.advance_with_events(1, &mut events, 10),
            Err(EventProcessError::HandlerFailed {
                sequence: 0,
                source: WorldError::TickOverflow,
                ..
            })
        ));
        assert_eq!(world.pending_event_count(), 0);
    }

    #[test]
    fn pending_event_can_be_cancelled_before_processing() {
        let mut world = World::new(28);
        world.start().unwrap();
        let cancelled = world
            .schedule_event(1, 0, "example.noop", 1, &1_u32)
            .unwrap();
        let retained = world
            .schedule_event(1, 0, "example.noop", 1, &2_u32)
            .unwrap();
        assert!(world.cancel_event(cancelled).unwrap());
        assert!(!world.cancel_event(cancelled).unwrap());
        assert_eq!(world.pending_event_count(), 1);

        let mut events = EventRegistry::new();
        events
            .register::<u32, _>("example.noop", 1, |_, _| Ok(()))
            .unwrap();
        let report = world.advance_with_events(1, &mut events, 10).unwrap();
        assert_eq!(report[0].processed_sequences, vec![retained]);
        assert_eq!(world.pending_event_count(), 0);
    }

    #[test]
    fn event_version_mismatch_keeps_event_queued() {
        let mut world = World::new(26);
        world.start().unwrap();
        world
            .schedule_event(1, 0, "example.versioned", 2, &5_u32)
            .unwrap();
        let mut events = EventRegistry::new();
        events
            .register::<u32, _>("example.versioned", 1, |_, _| Ok(()))
            .unwrap();

        assert!(matches!(
            world.advance_with_events(1, &mut events, 10),
            Err(EventProcessError::VersionMismatch {
                expected_version: 1,
                actual_version: 2,
                sequence: 0,
                ..
            })
        ));
        assert_eq!(world.pending_event_count(), 1);
    }

    #[test]
    fn event_queue_rejects_invalid_sequence_state() {
        let duplicate = Event {
            tick: 1,
            priority: 0,
            sequence: 0,
            event_type: "example.event".into(),
            schema_version: 1,
            payload: serde_json::Value::Null,
        };
        let invalid = EventQueueSnapshot {
            next_sequence: 1,
            events: vec![duplicate.clone(), duplicate],
        };
        assert_eq!(
            EventQueue::from_snapshot(invalid).unwrap_err(),
            EventQueueError::InvalidSnapshot
        );

        let exhausted = EventQueueSnapshot {
            next_sequence: u64::MAX,
            events: Vec::new(),
        };
        let mut queue = EventQueue::from_snapshot(exhausted).unwrap();
        assert_eq!(
            queue.schedule(1, 0, "example.event", 1, &0_u32),
            Err(EventQueueError::SequenceExhausted)
        );
    }

    #[test]
    fn pending_events_survive_world_snapshot_restore() {
        let mut world = World::new(25);
        world.start().unwrap();
        world
            .schedule_event(8, 3, "example.pending", 2, &"payload")
            .unwrap();
        let registry = world.component_registry();
        let snapshot = world.snapshot().unwrap();
        let mut restored = World::from_snapshot(snapshot, &registry).unwrap();
        assert_eq!(restored.pending_event_count(), 1);
        assert_eq!(
            restored
                .schedule_event(9, 0, "example.pending", 2, &"next")
                .unwrap(),
            1
        );
    }

    #[test]
    fn separate_worlds_keep_component_state_independent() {
        let mut first_world = World::new(101);
        let mut second_world = World::new(202);
        first_world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        second_world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        first_world.start().unwrap();
        second_world.start().unwrap();

        let first_entity = first_world.create_entity().unwrap();
        let second_entity = second_world.create_entity().unwrap();
        assert_eq!(first_entity, EntityId(1));
        assert_eq!(second_entity, EntityId(1));
        first_world
            .attach_component(first_entity, "example.position", &Position { x: 1, y: 2 })
            .unwrap();
        second_world
            .attach_component(
                second_entity,
                "example.position",
                &Position { x: 20, y: 30 },
            )
            .unwrap();

        first_world
            .update_component(first_entity, "example.position", &Position { x: 9, y: 9 })
            .unwrap();

        let first_position: Position = first_world
            .get_component(first_entity, "example.position")
            .unwrap()
            .unwrap();
        let second_position: Position = second_world
            .get_component(second_entity, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(first_position, Position { x: 9, y: 9 });
        assert_eq!(second_position, Position { x: 20, y: 30 });
    }

    #[test]
    fn owned_component_reads_do_not_mutate_world_state() {
        let mut world = World::new(18);
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        world.start().unwrap();
        let entity = world.create_entity().unwrap();
        world
            .attach_component(entity, "example.position", &Position { x: 3, y: 4 })
            .unwrap();

        let mut detached: Position = world
            .get_component(entity, "example.position")
            .unwrap()
            .unwrap();
        detached.x = 999;
        assert_eq!(detached.x, 999);

        let stored: Position = world
            .get_component(entity, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(stored, Position { x: 3, y: 4 });
    }

    #[test]
    fn system_context_rejects_undeclared_component_writes() {
        let mut world = World::new(29);
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        world.start().unwrap();
        let entity = world.create_entity().unwrap();
        world
            .attach_component(entity, "example.position", &Position { x: 1, y: 2 })
            .unwrap();

        let mut schedule = SystemSchedule::new();
        schedule
            .add_system(
                "unauthorized-writer",
                0,
                SystemAccess::default().read("example.position"),
                move |context| {
                    context.update_component(entity, "example.position", &Position { x: 99, y: 99 })
                },
            )
            .unwrap();

        assert_eq!(
            schedule.run(&mut world).unwrap_err(),
            SystemError::ExecutionFailed {
                system: "unauthorized-writer".into(),
                completed_systems: Vec::new(),
                source: WorldError::UndeclaredComponentWrite("example.position".into()),
            }
        );
        let stored: Position = world
            .get_component(entity, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(stored, Position { x: 1, y: 2 });
    }

    #[test]
    fn schedule_rejects_unknown_declared_component_schema() {
        let mut world = World::new(19);
        world.start().unwrap();
        let mut schedule = SystemSchedule::new();
        schedule
            .add_system(
                "missing-schema-system",
                0,
                SystemAccess::default().read("missing.schema"),
                |_| Ok(()),
            )
            .unwrap();

        assert_eq!(
            schedule.run(&mut world).unwrap_err(),
            SystemError::UnknownSchema {
                system: "missing-schema-system".into(),
                schema_id: "missing.schema".into(),
                completed_systems: Vec::new(),
            }
        );
    }

    #[test]
    fn typed_query_mutates_matching_entities_in_stable_order() {
        let mut world = World::new(15);
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        world
            .register_component_schema::<Velocity>("example.velocity", 1)
            .unwrap();
        world.start().unwrap();

        let first = world.create_entity().unwrap();
        let skipped = world.create_entity().unwrap();
        let third = world.create_entity().unwrap();
        world
            .attach_component(first, "example.position", &Position { x: 0, y: 0 })
            .unwrap();
        world
            .attach_component(first, "example.velocity", &Velocity(2))
            .unwrap();
        world
            .attach_component(skipped, "example.position", &Position { x: 10, y: 0 })
            .unwrap();
        world
            .attach_component(third, "example.position", &Position { x: 20, y: 0 })
            .unwrap();
        world
            .attach_component(third, "example.velocity", &Velocity(3))
            .unwrap();

        let mut visited = Vec::new();
        world
            .for_each2_mut::<Position, Velocity, _>(
                "example.position",
                "example.velocity",
                |entity, position, velocity| {
                    visited.push(entity);
                    position.x += velocity.0;
                },
            )
            .unwrap();

        assert_eq!(visited, vec![first, third]);
        let first_position: Position = world
            .get_component(first, "example.position")
            .unwrap()
            .unwrap();
        let skipped_position: Position = world
            .get_component(skipped, "example.position")
            .unwrap()
            .unwrap();
        let third_position: Position = world
            .get_component(third, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(first_position.x, 2);
        assert_eq!(skipped_position.x, 10);
        assert_eq!(third_position.x, 23);
    }

    #[test]
    fn component_data_is_included_in_world_snapshot() {
        let mut world = World::new(13);
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        world.start().unwrap();
        let entity = world.create_entity().unwrap();
        world
            .attach_component(entity, "example.position", &Position { x: 21, y: 34 })
            .unwrap();

        let restored =
            World::from_snapshot(world.snapshot().unwrap(), &world.component_registry()).unwrap();
        let position: Position = restored
            .get_component(entity, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(position, Position { x: 21, y: 34 });
    }

    #[test]
    fn malformed_component_snapshot_is_rejected() {
        let mut world = World::new(14);
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        world.start().unwrap();
        let entity = world.create_entity().unwrap();
        world
            .attach_component(entity, "example.position", &Position { x: 1, y: 2 })
            .unwrap();
        let mut snapshot = world.snapshot().unwrap();
        snapshot.components[0].schema_version = 99;
        assert_eq!(
            World::from_snapshot(snapshot, &world.component_registry()).unwrap_err(),
            WorldError::InvalidSnapshot
        );
    }
}
