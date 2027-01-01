//! Explicit Casio fx-580VN X hardware stack depth tracker (`Stack ERROR`).
//!
//! Hardware stack limits verified from `precision-and-rounding.md`:
//! - Numeric stack: 10 slots (in `Complex` mode, each value takes 2 slots -> effective max 5)
//! - Command stack: 24 slots (operators, open parens, function calls)
//! - Matrix stack: 3 slots
//! - Vector stack: 5 slots

use crate::types::{CalcMode, CasioError, CasioErrorCode};

pub const MAX_NUMERIC_STACK: u8 = 10;
pub const MAX_COMMAND_STACK: u8 = 24;
pub const MAX_MATRIX_STACK: u8 = 3;
pub const MAX_VECTOR_STACK: u8 = 5;

#[derive(Debug, Clone, Copy)]
pub struct StackTracker {
    mode: CalcMode,
    numeric: u8,
    command: u8,
    matrix: u8,
    vector: u8,
}

impl StackTracker {
    pub const fn new(mode: CalcMode) -> Self {
        Self {
            mode,
            numeric: 0,
            command: 0,
            matrix: 0,
            vector: 0,
        }
    }

    #[inline]
    const fn numeric_slot_cost(&self) -> u8 {
        match self.mode {
            CalcMode::Complex => 2,
            _ => 1,
        }
    }

    #[inline]
    pub fn push_numeric(&mut self, span: (usize, usize)) -> Result<(), CasioError> {
        let next = self.numeric.saturating_add(self.numeric_slot_cost());
        if next > MAX_NUMERIC_STACK {
            return Err(CasioError::with_span(
                CasioErrorCode::StackError,
                span.0,
                span.1,
            ));
        }
        self.numeric = next;
        Ok(())
    }

    #[inline]
    pub fn pop_numeric(&mut self) {
        self.numeric = self.numeric.saturating_sub(self.numeric_slot_cost());
    }

    #[inline]
    pub fn push_command(&mut self, span: (usize, usize)) -> Result<(), CasioError> {
        let next = self.command.saturating_add(1);
        if next > MAX_COMMAND_STACK {
            return Err(CasioError::with_span(
                CasioErrorCode::StackError,
                span.0,
                span.1,
            ));
        }
        self.command = next;
        Ok(())
    }

    #[inline]
    pub fn pop_command(&mut self) {
        self.command = self.command.saturating_sub(1);
    }

    #[inline]
    pub fn push_matrix(&mut self, span: (usize, usize)) -> Result<(), CasioError> {
        let next = self.matrix.saturating_add(1);
        if next > MAX_MATRIX_STACK {
            return Err(CasioError::with_span(
                CasioErrorCode::StackError,
                span.0,
                span.1,
            ));
        }
        self.matrix = next;
        Ok(())
    }

    #[inline]
    pub fn pop_matrix(&mut self) {
        self.matrix = self.matrix.saturating_sub(1);
    }

    #[inline]
    pub fn push_vector(&mut self, span: (usize, usize)) -> Result<(), CasioError> {
        let next = self.vector.saturating_add(1);
        if next > MAX_VECTOR_STACK {
            return Err(CasioError::with_span(
                CasioErrorCode::StackError,
                span.0,
                span.1,
            ));
        }
        self.vector = next;
        Ok(())
    }

    #[inline]
    pub fn pop_vector(&mut self) {
        self.vector = self.vector.saturating_sub(1);
    }
}
