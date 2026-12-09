// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Fixed-capacity, zero-reallocation history ring buffer for time-series telemetry.
//!
//! Designed for storing 60-second (`HISTORY_60S_CAPACITY`) and 300-second
//! (`HISTORY_300S_CAPACITY`) sparkline histories at 1 Hz without any heap growth
//! or reallocation after initialization.

use std::fmt;

/// Default capacity for 1-minute history at 1 Hz polling.
pub const HISTORY_60S_CAPACITY: usize = 60;

/// Default capacity for 5-minute history at 1 Hz polling.
pub const HISTORY_300S_CAPACITY: usize = 300;

/// Fixed-capacity ring buffer that never reallocates after construction.
///
/// Elements are ordered from oldest to newest when iterated via [`RingBuffer::iter`].
/// Pushing into a full buffer overwrites the oldest entry in place in O(1) time.
#[derive(Clone)]
pub struct RingBuffer<T> {
    buf: Vec<T>,
    cap: usize,
    /// Index of the oldest element once the buffer has wrapped; `0` while filling.
    head: usize,
}

impl<T: PartialEq> PartialEq for RingBuffer<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl<T: Eq> Eq for RingBuffer<T> {}

impl<T: fmt::Debug> fmt::Debug for RingBuffer<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RingBuffer")
            .field("len", &self.len())
            .field("cap", &self.cap)
            .field("head", &self.head)
            .field("buf", &self.iter().collect::<Vec<_>>())
            .finish()
    }
}

impl<T> RingBuffer<T> {
    /// Allocates a new ring buffer with exact fixed capacity `capacity`.
    ///
    /// A `capacity` of `0` creates a non-allocating no-op buffer that drops pushed items.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            buf: Vec::with_capacity(capacity),
            cap: capacity,
            head: 0,
        }
    }

    /// Creates a 60-sample ring buffer (60s history at 1 Hz).
    pub fn new_60s() -> Self {
        Self::with_capacity(HISTORY_60S_CAPACITY)
    }

    /// Creates a 300-sample ring buffer (5-minute history at 1 Hz).
    pub fn new_300s() -> Self {
        Self::with_capacity(HISTORY_300S_CAPACITY)
    }

    /// Pushes `value` as the newest sample, overwriting the oldest sample if full.
    ///
    /// Guaranteed never to reallocate `self`'s backing storage.
    pub fn push(&mut self, value: T) {
        if self.cap == 0 {
            return;
        }
        if self.buf.len() < self.cap {
            self.buf.push(value);
        } else {
            self.buf[self.head] = value;
            self.head += 1;
            if self.head == self.cap {
                self.head = 0;
            }
        }
    }

    /// Removes all samples while retaining the preallocated backing buffer.
    pub fn clear(&mut self) {
        self.buf.clear();
        self.head = 0;
    }

    /// Returns the number of stored samples (`<= capacity()`).
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    /// Returns the fixed maximum capacity of the buffer.
    pub const fn capacity(&self) -> usize {
        self.cap
    }

    /// Returns `true` if the buffer contains zero samples.
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    /// Returns `true` if the buffer has reached its fixed capacity.
    pub fn is_full(&self) -> bool {
        self.buf.len() == self.cap
    }

    /// Returns a reference to the most recently pushed sample, if any.
    pub fn latest(&self) -> Option<&T> {
        let len = self.buf.len();
        if len == 0 {
            return None;
        }
        if len < self.cap {
            self.buf.last()
        } else {
            let idx = if self.head == 0 {
                self.cap - 1
            } else {
                self.head - 1
            };
            self.buf.get(idx)
        }
    }

    /// Returns a reference to the oldest stored sample, if any.
    pub fn oldest(&self) -> Option<&T> {
        if self.buf.is_empty() {
            return None;
        }
        self.buf.get(self.head)
    }

    /// Returns the sample at `index` counting from oldest (`0`) to newest (`len() - 1`).
    pub fn get(&self, index: usize) -> Option<&T> {
        let len = self.buf.len();
        if index >= len {
            return None;
        }
        let physical = if len < self.cap {
            index
        } else {
            (self.head + index) % self.cap
        };
        self.buf.get(physical)
    }

    /// Iterates over stored samples from oldest to newest.
    pub fn iter(&self) -> RingIter<'_, T> {
        RingIter {
            ring: self,
            front: 0,
            back: self.buf.len(),
        }
    }
}

/// Chronological (oldest-to-newest) iterator over a [`RingBuffer`].
#[derive(Debug)]
pub struct RingIter<'a, T> {
    ring: &'a RingBuffer<T>,
    front: usize,
    back: usize,
}

impl<'a, T> Iterator for RingIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.front >= self.back {
            return None;
        }
        let item = self.ring.get(self.front);
        self.front += 1;
        item
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.back.saturating_sub(self.front);
        (remaining, Some(remaining))
    }
}

impl<T> DoubleEndedIterator for RingIter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front >= self.back {
            return None;
        }
        self.back -= 1;
        self.ring.get(self.back)
    }
}

impl<T> ExactSizeIterator for RingIter<'_, T> {}

impl<'a, T> IntoIterator for &'a RingBuffer<T> {
    type Item = &'a T;
    type IntoIter = RingIter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_reallocation_across_heavy_wraparound() {
        let mut ring = RingBuffer::<u64>::with_capacity(60);
        let initial_ptr = ring.buf.as_ptr();
        let initial_cap = ring.buf.capacity();
        assert_eq!(initial_cap, 60);
        assert!(ring.is_empty());

        for i in 0_u64..10_000 {
            ring.push(i);
            assert_eq!(
                ring.buf.as_ptr(),
                initial_ptr,
                "backing allocation moved at push {i}"
            );
            assert_eq!(
                ring.buf.capacity(),
                initial_cap,
                "backing capacity grew at push {i}"
            );
        }

        assert_eq!(ring.len(), 60);
        assert!(ring.is_full());
        assert_eq!(ring.oldest(), Some(&9_940));
        assert_eq!(ring.latest(), Some(&9_999));

        let collected: Vec<u64> = ring.iter().copied().collect();
        let expected: Vec<u64> = (9_940..10_000).collect();
        assert_eq!(collected, expected);
    }

    #[test]
    fn wraparound_ordering_and_double_ended_iter() {
        let mut ring = RingBuffer::with_capacity(4);
        assert_eq!(ring.latest(), None);
        assert_eq!(ring.oldest(), None);

        ring.push(10);
        ring.push(20);
        assert_eq!(ring.len(), 2);
        assert_eq!(ring.oldest(), Some(&10));
        assert_eq!(ring.latest(), Some(&20));
        assert_eq!(ring.iter().copied().collect::<Vec<_>>(), vec![10, 20]);

        ring.push(30);
        ring.push(40);
        assert_eq!(ring.len(), 4);
        assert_eq!(ring.oldest(), Some(&10));
        assert_eq!(ring.latest(), Some(&40));

        ring.push(50);
        assert_eq!(ring.len(), 4);
        assert_eq!(ring.oldest(), Some(&20));
        assert_eq!(ring.latest(), Some(&50));
        assert_eq!(
            ring.iter().copied().collect::<Vec<_>>(),
            vec![20, 30, 40, 50]
        );
        assert_eq!(
            ring.iter().rev().copied().collect::<Vec<_>>(),
            vec![50, 40, 30, 20]
        );

        ring.push(60);
        ring.push(70);
        assert_eq!(ring.get(0), Some(&40));
        assert_eq!(ring.get(3), Some(&70));
        assert_eq!(ring.get(4), None);
        assert_eq!(ring.iter().len(), 4);
    }

    #[test]
    fn helpers_clear_and_edge_capacities() {
        let r60 = RingBuffer::<u32>::new_60s();
        assert_eq!(r60.capacity(), 60);
        let r300 = RingBuffer::<u32>::new_300s();
        assert_eq!(r300.capacity(), 300);

        let mut zero = RingBuffer::<u32>::with_capacity(0);
        zero.push(1);
        assert!(zero.is_empty());
        assert_eq!(zero.latest(), None);
        assert_eq!(zero.iter().count(), 0);

        let mut one = RingBuffer::with_capacity(1);
        one.push(1);
        assert_eq!(one.latest(), Some(&1));
        one.push(2);
        assert_eq!(one.latest(), Some(&2));
        assert_eq!(one.oldest(), Some(&2));
        assert_eq!(one.iter().copied().collect::<Vec<_>>(), vec![2]);

        let ptr_before_clear = one.buf.as_ptr();
        one.clear();
        assert!(one.is_empty());
        assert_eq!(one.buf.as_ptr(), ptr_before_clear);
        one.push(99);
        assert_eq!(one.latest(), Some(&99));
    }

    #[test]
    fn logical_equality_ignores_internal_wrap_layout() {
        let mut unwrapped = RingBuffer::with_capacity(4);
        unwrapped.push(20);
        unwrapped.push(30);
        unwrapped.push(40);
        unwrapped.push(50);

        let mut wrapped = RingBuffer::with_capacity(4);
        wrapped.push(10);
        wrapped.push(20);
        wrapped.push(30);
        wrapped.push(40);
        wrapped.push(50);

        assert_eq!(unwrapped.head, 0);
        assert_eq!(wrapped.head, 1);
        assert_ne!(unwrapped.buf, wrapped.buf);
        assert_eq!(unwrapped, wrapped);

        let mut different_cap_same_seq = RingBuffer::with_capacity(8);
        for v in [20, 30, 40, 50] {
            different_cap_same_seq.push(v);
        }
        assert_eq!(wrapped, different_cap_same_seq);

        different_cap_same_seq.push(60);
        assert_ne!(wrapped, different_cap_same_seq);

        let mut different_order = RingBuffer::with_capacity(4);
        for v in [20, 40, 30, 50] {
            different_order.push(v);
        }
        assert_ne!(wrapped, different_order);
    }
}
