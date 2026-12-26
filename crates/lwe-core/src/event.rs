use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub tick: u64,
    pub priority: i32,
    pub sequence: u64,
    pub payload: String,
}

#[derive(Debug, Default, Clone)]
pub struct EventQueue {
    next_sequence: u64,
    events: Vec<Event>,
}

impl EventQueue {
    pub fn schedule(&mut self, tick: u64, priority: i32, payload: String) -> u64 {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);
        self.events.push(Event {
            tick,
            priority,
            sequence,
            payload,
        });
        sequence
    }

    pub fn drain_due(&mut self, current_tick: u64) -> Vec<Event> {
        let mut due = Vec::new();
        let mut pending = Vec::new();
        for event in self.events.drain(..) {
            if event.tick <= current_tick {
                due.push(event);
            } else {
                pending.push(event);
            }
        }
        self.events = pending;
        due.sort_by_key(|e| (e.tick, std::cmp::Reverse(e.priority), e.sequence));
        due
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}
