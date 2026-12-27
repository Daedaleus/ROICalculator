//! Frame range of an application.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FrameRangeError {
    #[error("start frame is not a whole number: {0:?}")]
    InvalidStart(String),
    #[error("end frame is not a whole number: {0:?}")]
    InvalidEnd(String),
    #[error("end frame {end} is not after start frame {start}")]
    Empty { start: usize, end: usize },
}

/// Frames of an application: from `start` up to, but not including, `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRange {
    start: usize,
    end: usize,
}

impl FrameRange {
    pub fn new(start: usize, end: usize) -> Result<Self, FrameRangeError> {
        if end > start {
            Ok(Self { start, end })
        } else {
            Err(FrameRangeError::Empty { start, end })
        }
    }

    /// Reads the range from two text inputs.
    pub fn parse(start: &str, end: &str) -> Result<Self, FrameRangeError> {
        let start_frame = start
            .trim()
            .parse()
            .map_err(|_| FrameRangeError::InvalidStart(start.to_owned()))?;
        let end_frame = end
            .trim()
            .parse()
            .map_err(|_| FrameRangeError::InvalidEnd(end.to_owned()))?;
        Self::new(start_frame, end_frame)
    }

    pub fn start(self) -> usize {
        self.start
    }

    pub fn end(self) -> usize {
        self.end
    }
}

#[cfg(test)]
#[path = "../tests/frames.rs"]
mod tests;
