#![forbid(unsafe_code)]
//! Craft vector path and SVG geometry engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VectorError {
    #[error("empty vector path")]
    EmptyPath,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PathCmd {
    MoveTo(Point2D),
    LineTo(Point2D),
    Close,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorPath {
    pub id: String,
    pub stroke: String,
    pub fill: String,
    pub commands: Vec<PathCmd>,
}

impl VectorPath {
    pub fn new(id: impl Into<String>, stroke: impl Into<String>, fill: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            stroke: stroke.into(),
            fill: fill.into(),
            commands: Vec::new(),
        }
    }

    pub fn push(&mut self, cmd: PathCmd) {
        self.commands.push(cmd);
    }

    pub fn translate(&mut self, dx: f64, dy: f64) {
        for cmd in &mut self.commands {
            if let PathCmd::MoveTo(p) | PathCmd::LineTo(p) = cmd {
                p.x += dx;
                p.y += dy;
            }
        }
    }

    pub fn to_svg_d(&self) -> Result<String, VectorError> {
        if self.commands.is_empty() {
            return Err(VectorError::EmptyPath);
        }
        let parts: Vec<String> = self
            .commands
            .iter()
            .map(|c| match c {
                PathCmd::MoveTo(p) => format!("M {} {}", p.x, p.y),
                PathCmd::LineTo(p) => format!("L {} {}", p.x, p.y),
                PathCmd::Close => "Z".to_string(),
            })
            .collect();
        Ok(parts.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_path_translate_and_svg_d_aaa() {
        // Arrange
        let mut p = VectorPath::new("tri", "#000", "#2563eb");
        p.push(PathCmd::MoveTo(Point2D { x: 0.0, y: 0.0 }));
        p.push(PathCmd::LineTo(Point2D { x: 10.0, y: 0.0 }));
        p.push(PathCmd::Close);

        // Act
        p.translate(5.0, 5.0);
        let d = p.to_svg_d().unwrap();

        // Assert
        assert_eq!(d, "M 5 5 L 15 5 Z");
    }

    #[test]
    fn test_empty_path_fails_fast_aaa() {
        // Arrange
        let p = VectorPath::new("empty", "#000", "none");

        // Act & Assert
        assert_eq!(p.to_svg_d(), Err(VectorError::EmptyPath));
    }
}
