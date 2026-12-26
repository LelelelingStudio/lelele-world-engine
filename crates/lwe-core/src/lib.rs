//! The first executable, headless runtime primitives for Lelele World Engine.
//! Copyright (c) 2026 Leleleling Studio. Licensed under Apache-2.0.

mod component;
mod event;
mod world;

pub use component::{ComponentEntry, ComponentRegistry, ComponentSchema};
pub use event::{Event, EventQueue};
pub use world::{EntityId, World, WorldError, WorldSnapshot};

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

    #[test]
    fn events_are_ordered_by_tick_priority_and_sequence() {
        let mut queue = EventQueue::default();
        queue.schedule(2, 0, "later-priority".into());
        queue.schedule(2, 5, "higher-priority".into());
        queue.schedule(1, 0, "earlier-tick".into());
        let due = queue.drain_due(2);
        assert_eq!(
            due.iter().map(|e| e.payload.as_str()).collect::<Vec<_>>(),
            vec!["earlier-tick", "higher-priority", "later-priority"]
        );
    }
}
