//! The first executable, headless runtime primitives for Lelele World Engine.
//! Copyright (c) 2026 Leleleling Studio. Licensed under Apache-2.0.

mod event;
mod world;

pub use event::{Event, EventQueue};
pub use world::{EntityId, World, WorldError, WorldSnapshot};

#[cfg(test)]
mod tests {
    use super::*;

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
        let snapshot = world.snapshot();
        let restored = World::from_snapshot(snapshot).unwrap();
        assert_eq!(restored.tick(), 5);
        assert_eq!(restored.next_entity_id(), 2);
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
