//! Topic-based structured logging without global state.

use std::collections::VecDeque;

const DEFAULT_MAX_LOG_ENTRIES: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub seq: u64,
    pub level: LogLevel,
    pub topic: &'static str,
    pub message: String,
}

pub trait LogSink {
    fn record(&mut self, level: LogLevel, topic: &'static str, message: String);
}

pub trait LogSinkExt: LogSink {
    fn debug(&mut self, topic: &'static str, message: impl Into<String>) {
        self.record(LogLevel::Debug, topic, message.into());
    }

    fn info(&mut self, topic: &'static str, message: impl Into<String>) {
        self.record(LogLevel::Info, topic, message.into());
    }

    fn warn(&mut self, topic: &'static str, message: impl Into<String>) {
        self.record(LogLevel::Warn, topic, message.into());
    }

    fn error(&mut self, topic: &'static str, message: impl Into<String>) {
        self.record(LogLevel::Error, topic, message.into());
    }
}

impl<T: LogSink + ?Sized> LogSinkExt for T {}

#[derive(Debug, Clone)]
pub struct RingLog {
    entries: VecDeque<LogEntry>,
    max_entries: usize,
    next_seq: u64,
}

impl RingLog {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: VecDeque::with_capacity(max_entries),
            max_entries,
            next_seq: 1,
        }
    }

    pub fn entries(&self) -> &VecDeque<LogEntry> {
        &self.entries
    }

    pub fn since(&self, seq: u64) -> impl Iterator<Item = &LogEntry> {
        self.entries.iter().filter(move |entry| entry.seq > seq)
    }

    pub fn by_topic<'a>(
        &'a self,
        topic: &'a str,
    ) -> impl Iterator<Item = &'a LogEntry> {
        self.entries
            .iter()
            .filter(move |entry| entry.topic == topic)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

impl Default for RingLog {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_LOG_ENTRIES)
    }
}

impl LogSink for RingLog {
    fn record(
        &mut self,
        level: LogLevel,
        topic: &'static str,
        message: String,
    ) {
        if self.max_entries == 0 {
            return;
        }

        if self.entries.len() >= self.max_entries {
            self.entries.pop_front();
        }

        let seq = self.next_seq;
        self.next_seq += 1;

        self.entries.push_back(LogEntry {
            seq,
            level,
            topic,
            message,
        });
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn ring_log_evicts_oldest_and_keeps_monotonic_seq() {
        let mut log = RingLog::new(3);

        log.info("paintings", "one");
        log.debug("paintings", "two");
        log.warn("music_discs", "three");
        log.error("export", "four");

        assert_eq!(log.entries().len(), 3);

        let seqs: Vec<u64> = log.entries().iter().map(|e| e.seq).collect();

        assert_eq!(seqs, vec![2, 3, 4]);
    }

    #[test]
    fn since_and_by_topic_filter_entries() {
        let mut log = RingLog::new(10);

        log.info("paintings", "a");
        log.info("music_discs", "b");
        log.warn("paintings", "c");

        let after_one: Vec<&str> =
            log.since(1).map(|e| e.message.as_str()).collect();

        assert_eq!(after_one, vec!["b", "c"]);

        let paintings: Vec<&str> = log
            .by_topic("paintings")
            .map(|e| e.message.as_str())
            .collect();

        assert_eq!(paintings, vec!["a", "c"]);
    }
}
