use super::pipeline::{Pipeline, timestamp};
use gst::{ClockTime as Time, SeekFlags, State};
use std::{
    path::Path,
    time::{Duration, Instant},
};

// An independent video-only pipeline scans forward from a keyframe without a
// presentation clock. Cache timestamps only, never a GOP of decoded pictures.
pub struct Index {
    scan: Pipeline,
    times: Vec<u64>,
    end: bool,
}

impl Index {
    pub fn new(path: &Path) -> Result<Self, String> {
        let scan = Pipeline::new(path, true)?;
        scan.set(State::Paused)?;
        scan.preroll()?;
        Ok(Self {
            scan,
            times: Vec::new(),
            end: false,
        })
    }

    pub fn adjacent(&mut self, position: u64, forward: bool) -> Result<Option<u64>, String> {
        if !self.covers(position, forward) {
            self.fill(position)?;
        }
        Ok(neighbor(&self.times, position, forward))
    }

    fn covers(&self, pos: u64, forward: bool) -> bool {
        let i = self.times.partition_point(|t| *t <= pos);
        i > 0 && (i < self.times.len() || self.end) && (forward || i > 1 || self.times[0] == 0)
    }

    fn fill(&mut self, pos: u64) -> Result<(), String> {
        self.times.clear();
        self.end = false;
        self.scan.seek(
            // A seek can land inside the first frame of a GOP. Include the
            // preceding keyframe even if the playhead is past its successor.
            pos.saturating_sub(1_000_000_000),
            1.,
            SeekFlags::KEY_UNIT | SeekFlags::SNAP_BEFORE,
        )?;
        self.scan.set(State::Playing)?;
        let result = self.collect(pos);
        self.scan.set(State::Paused)?;
        result
    }

    fn collect(&mut self, pos: u64) -> Result<(), String> {
        let until = Instant::now() + Duration::from_secs(5);
        let mut after = 0;
        while Instant::now() < until {
            let Some(sample) = self.scan.sink.try_pull_sample(Time::from_mseconds(100)) else {
                if self.scan.sink.is_eos() {
                    self.end = true;
                    return Ok(());
                }
                continue;
            };
            if let Some(t) = timestamp(&sample)
                && self.times.last().is_none_or(|last| t > *last)
            {
                self.times.push(t);
                if t > pos {
                    after += 1;
                }
                if after >= 8 {
                    return Ok(());
                }
            }
        }
        Err(self.scan.problem("Finding the adjacent frame timed out."))
    }
}

fn neighbor(times: &[u64], position: u64, forward: bool) -> Option<u64> {
    let upper = times.partition_point(|t| *t <= position);
    if forward {
        times.get(upper).copied()
    } else {
        upper.checked_sub(2).map(|i| times[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn irregular_intervals_and_boundaries() {
        let times = [0, 32, 100, 117, 190];
        assert_eq!(neighbor(&times, 0, false), None);
        assert_eq!(neighbor(&times, 190, true), None);
        assert_eq!(neighbor(&times, 115, false), Some(32));
        assert_eq!(neighbor(&times, 115, true), Some(117));
        for &t in &times[1..] {
            let prev = neighbor(&times, t, false).unwrap();
            assert_eq!(neighbor(&times, prev, true), Some(t));
        }
    }
}
