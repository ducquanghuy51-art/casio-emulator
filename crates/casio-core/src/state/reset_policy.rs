//! Machine state facade and exact Casio fx-580VN X Reset / Mode-Switch retention rules
//! verified against `casio-fx580vnx-kb/03-specs/00-global-behavior/memory-and-variables.md`.

use crate::state::memory::MemoryStore;
use crate::state::setup::SetupState;
use crate::types::{CalcMode, LineSyntax, StatusIndicatorId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetKind {
    /// `SHIFT + 9 -> 1: Setup Data` — resets SETUP options & mode to Calculate; keeps variables & M.
    SetupData,
    /// `SHIFT + 9 -> 2: Memory` — clears Ans, PreAns, A–F, x/y/z, M, mode buffers; keeps SETUP.
    Memory,
    /// `SHIFT + 9 -> 3: Initialize All` — resets both SETUP and Memory and switches to Calculate.
    InitializeAll,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MachineState {
    pub mode: CalcMode,
    pub setup: SetupState,
    pub memory: MemoryStore,
    pub shift_active: bool,
    pub alpha_active: bool,
    pub sto_active: bool,
}

impl Default for MachineState {
    fn default() -> Self {
        Self::new()
    }
}

impl MachineState {
    pub fn new() -> Self {
        Self {
            mode: CalcMode::Calculate,
            setup: SetupState::default(),
            memory: MemoryStore::new(),
            shift_active: false,
            alpha_active: false,
            sto_active: false,
        }
    }

    pub fn reset(&mut self, kind: ResetKind) {
        self.shift_active = false;
        self.alpha_active = false;
        self.sto_active = false;
        match kind {
            ResetKind::SetupData => {
                self.setup = SetupState::default();
                self.switch_mode(CalcMode::Calculate);
            }
            ResetKind::Memory => {
                self.memory.clear_all_memory();
            }
            ResetKind::InitializeAll => {
                self.setup = SetupState::default();
                self.memory.clear_all_memory();
                self.mode = CalcMode::Calculate;
            }
        }
    }

    /// Switches active `MENU` mode following exact hardware data-retention rules:
    /// - Always clears calculation history and transient modifier keys.
    /// - Leaving `Matrix` clears `MatA–MatD` & `MatAns`.
    /// - Leaving `Vector` clears `VctA–VctD` & `VctAns`.
    /// - Leaving `Statistics` clears the statistics data table.
    /// - Leaving `Distribution` clears the distribution `List`.
    /// - Always preserves `Ans`, `A–F`, `x, y, z`, `M`, and `SETUP`.
    pub fn switch_mode(&mut self, next: CalcMode) {
        let prev = self.mode;
        self.shift_active = false;
        self.alpha_active = false;
        self.sto_active = false;
        self.memory.clear_history();

        if prev != next {
            match prev {
                CalcMode::Matrix => self.memory.clear_matrices(),
                CalcMode::Vector => self.memory.clear_vectors(),
                CalcMode::Statistics => self.memory.clear_statistics(),
                CalcMode::Distribution => self.memory.clear_distribution(),
                CalcMode::Table => self.memory.clear_table(),
                _ => {}
            }
        }
        self.mode = next;
    }

    /// Natural (2D) input. Base-N, Matrix, Vector, Statistics and Distribution always use one line,
    /// whatever `SETUP` says: the official screens of these modes never show `IND_MATH`.
    /// How a line of this mode is split into elements.
    pub fn line_syntax(&self) -> LineSyntax {
        match self.mode {
            CalcMode::BaseN => LineSyntax::BaseN,
            _ if self.is_math_input() => LineSyntax::Math,
            _ => LineSyntax::Linear,
        }
    }

    pub fn is_math_input(&self) -> bool {
        let one_line = matches!(
            self.mode,
            CalcMode::BaseN
                | CalcMode::Matrix
                | CalcMode::Vector
                | CalcMode::Statistics
                | CalcMode::Distribution
        );
        !one_line && self.setup.input_output.is_math_input()
    }

    /// Computes active LCD status indicators from current machine state.
    pub fn active_indicators(&self) -> Vec<StatusIndicatorId> {
        let mut inds = Vec::with_capacity(10);
        if self.shift_active {
            inds.push(StatusIndicatorId::Shift);
        }
        if self.alpha_active {
            inds.push(StatusIndicatorId::Alpha);
        }
        if !self.memory.independent_m.is_zero() {
            inds.push(StatusIndicatorId::Mem);
        }
        if self.sto_active {
            inds.push(StatusIndicatorId::Sto);
        }
        if self.mode != CalcMode::BaseN {
            inds.push(match self.setup.angle_unit {
                crate::types::AngleUnit::Degree => StatusIndicatorId::Deg,
                crate::types::AngleUnit::Radian => StatusIndicatorId::Rad,
                crate::types::AngleUnit::Gradian => StatusIndicatorId::Gra,
            });
        }
        match self.setup.number_format {
            crate::types::NumberFormat::Fix(_) => inds.push(StatusIndicatorId::Fix),
            crate::types::NumberFormat::Sci(_) => inds.push(StatusIndicatorId::Sci),
            crate::types::NumberFormat::Norm1 | crate::types::NumberFormat::Norm2 => {}
        }
        if self.is_math_input() {
            inds.push(StatusIndicatorId::Math);
        }
        if self.setup.engineer_symbol {
            inds.push(StatusIndicatorId::EngSym);
        }
        if self.mode == CalcMode::Complex {
            match self.setup.complex_format {
                crate::types::ComplexFormat::Rectangular => {
                    inds.push(StatusIndicatorId::ComplexRect)
                }
                crate::types::ComplexFormat::Polar => inds.push(StatusIndicatorId::ComplexPolar),
            }
        }
        if self.mode == CalcMode::Verify {
            inds.push(StatusIndicatorId::Verify);
        }
        inds
    }
}
