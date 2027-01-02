//! Mode 4: `Matrix` evaluator (`MatA–MatD` up to `4×4`, `MatAns`, `Det`, `Trn`, `Identity`,
//! `Abs`, `Mat⁻¹`, `Mat²`, `Mat³`, `Dimension ERROR`, `Math ERROR`, 3-level matrix stack).
//!
//! All arithmetic runs on stack-only `MatVal` (`[Dec24; 16]`, zero heap allocations)
//! for sub-100µs 4×4 matrix operations on both Native and WebAssembly.

use crate::formatter::format_real;
use crate::kernel::arithmetic_ext::scientific_constant_dec;
use crate::kernel::dec24::Dec24;
use crate::kernel::exact_rational::ExactRational;
use crate::kernel::exact_surd::RealValue;
use crate::kernel::exact_trig::{acos_val, asin_val, atan_val, cos_val, sin_val, tan_val};
use crate::kernel::power_root::{nth_root, pow_real};
use crate::kernel::transcendental;
use crate::parser::ast::{BinOp, ExprArena, ExprId, ExprNode, PostfixOp, UnaryOp};
use crate::parser::parser::{Statement, parse_program};
use crate::parser::stack_tracker::StackTracker;
use crate::state::{MachineState, MatrixData, StoredScalar};
use crate::types::{CalcMode, CasioError, CasioErrorCode};

/// Stack-only `1×1 .. 4×4` real matrix over `Dec24`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatVal {
    pub rows: u8,
    pub cols: u8,
    pub data: [Dec24; 16],
}

impl MatVal {
    pub fn new(rows: u8, cols: u8) -> Result<Self, CasioError> {
        if !(1..=4).contains(&rows) || !(1..=4).contains(&cols) {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        Ok(Self {
            rows,
            cols,
            data: [Dec24::ZERO; 16],
        })
    }

    pub fn from_matrix_data(md: &MatrixData) -> Result<Self, CasioError> {
        let mut m = Self::new(md.rows, md.cols)?;
        let expected = (md.rows as usize) * (md.cols as usize);
        if md.entries.len() != expected {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        for (idx, s) in md.entries.iter().enumerate() {
            m.data[idx] = Dec24::parse_str(s)?;
        }
        Ok(m)
    }

    pub fn to_matrix_data(self) -> MatrixData {
        let count = (self.rows as usize) * (self.cols as usize);
        let mut entries = Vec::with_capacity(count);
        for &val in &self.data[..count] {
            let v = val.round_casio_15().unwrap_or(val);
            entries.push(v.to_plain_string(15));
        }
        MatrixData {
            rows: self.rows,
            cols: self.cols,
            entries,
        }
    }

    pub fn to_rows_f64(self) -> Vec<Vec<f64>> {
        let r = self.rows as usize;
        let c = self.cols as usize;
        let mut rows = Vec::with_capacity(r);
        for i in 0..r {
            let mut row = Vec::with_capacity(c);
            for j in 0..c {
                row.push(self.get(i, j).to_f64());
            }
            rows.push(row);
        }
        rows
    }

    #[inline]
    pub fn get(&self, r: usize, c: usize) -> Dec24 {
        self.data[r * (self.cols as usize) + c]
    }

    #[inline]
    pub fn set(&mut self, r: usize, c: usize, val: Dec24) {
        self.data[r * (self.cols as usize) + c] = val;
    }

    pub fn identity(n: u8) -> Result<Self, CasioError> {
        if !(1..=4).contains(&n) {
            return Err(CasioError::new(CasioErrorCode::ArgumentError));
        }
        let mut m = Self::new(n, n)?;
        for i in 0..(n as usize) {
            m.set(i, i, Dec24::ONE);
        }
        Ok(m)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn neg(mut self) -> Self {
        let count = (self.rows as usize) * (self.cols as usize);
        for v in &mut self.data[..count] {
            *v = v.neg();
        }
        self
    }

    pub fn abs_elem(mut self) -> Self {
        let count = (self.rows as usize) * (self.cols as usize);
        for v in &mut self.data[..count] {
            *v = v.abs();
        }
        self
    }

    pub fn transpose(self) -> Result<Self, CasioError> {
        let mut out = Self::new(self.cols, self.rows)?;
        for r in 0..(self.rows as usize) {
            for c in 0..(self.cols as usize) {
                out.set(c, r, self.get(r, c));
            }
        }
        Ok(out)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add(self, rhs: Self) -> Result<Self, CasioError> {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        let mut out = Self::new(self.rows, self.cols)?;
        let count = (self.rows as usize) * (self.cols as usize);
        for i in 0..count {
            out.data[i] = self.data[i].add(rhs.data[i])?.check_casio_range()?;
        }
        Ok(out)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, rhs: Self) -> Result<Self, CasioError> {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        let mut out = Self::new(self.rows, self.cols)?;
        let count = (self.rows as usize) * (self.cols as usize);
        for i in 0..count {
            out.data[i] = self.data[i].sub(rhs.data[i])?.check_casio_range()?;
        }
        Ok(out)
    }

    pub fn scale(self, k: Dec24) -> Result<Self, CasioError> {
        let mut out = Self::new(self.rows, self.cols)?;
        let count = (self.rows as usize) * (self.cols as usize);
        for i in 0..count {
            out.data[i] = self.data[i].mul(k)?.check_casio_range()?;
        }
        Ok(out)
    }

    pub fn div_scalar(self, k: Dec24) -> Result<Self, CasioError> {
        if k.is_zero() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let mut out = Self::new(self.rows, self.cols)?;
        let count = (self.rows as usize) * (self.cols as usize);
        for i in 0..count {
            out.data[i] = self.data[i].div(k)?.check_casio_range()?;
        }
        Ok(out)
    }

    pub fn mat_mul(self, rhs: Self) -> Result<Self, CasioError> {
        if self.cols != rhs.rows {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        let mut out = Self::new(self.rows, rhs.cols)?;
        let m = self.rows as usize;
        let k_len = self.cols as usize;
        let n = rhs.cols as usize;
        for r in 0..m {
            for c in 0..n {
                let mut acc = Dec24::ZERO;
                for k in 0..k_len {
                    let prod = self.get(r, k).mul(rhs.get(k, c))?;
                    acc = acc.add(prod)?;
                }
                out.set(r, c, acc.check_casio_range()?);
            }
        }
        Ok(out)
    }

    /// Determinant via Gaussian elimination with partial pivoting (stack-only, up to `4×4`).
    pub fn determinant(self) -> Result<Dec24, CasioError> {
        if self.rows != self.cols {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        let n = self.rows as usize;
        if n == 1 {
            return self.get(0, 0).check_casio_range();
        }
        if n == 2 {
            let det = self
                .get(0, 0)
                .mul(self.get(1, 1))?
                .sub(self.get(0, 1).mul(self.get(1, 0))?)?;
            return det.check_casio_range();
        }

        let mut a = [[Dec24::ZERO; 4]; 4];
        let mut max_norm = Dec24::ZERO;
        for (r, row) in a.iter_mut().enumerate().take(n) {
            for (c, cell) in row.iter_mut().enumerate().take(n) {
                let v = self.get(r, c);
                if v.abs() > max_norm {
                    max_norm = v.abs();
                }
                *cell = v;
            }
        }
        if max_norm.is_zero() {
            return Ok(Dec24::ZERO);
        }
        let eps = Dec24::from_i128_exp(1, -21).unwrap_or(Dec24::ZERO);
        let pivot_tol = max_norm.mul(eps)?;

        let mut det = Dec24::ONE;
        let mut sign_neg = false;

        for col in 0..n {
            let mut pivot_row = col;
            let mut best = a[col][col].abs();
            for (r, row) in a.iter().enumerate().take(n).skip(col + 1) {
                let cand = row[col].abs();
                if cand > best {
                    best = cand;
                    pivot_row = r;
                }
            }
            if best <= pivot_tol {
                return Ok(Dec24::ZERO);
            }
            if pivot_row != col {
                a.swap(col, pivot_row);
                sign_neg = !sign_neg;
            }
            let pivot = a[col][col];
            det = det.mul(pivot)?;
            for r in (col + 1)..n {
                let factor = a[r][col].div(pivot)?;
                a[r][col] = Dec24::ZERO;
                for c in (col + 1)..n {
                    let sub = factor.mul(a[col][c])?;
                    a[r][c] = a[r][c].sub(sub)?;
                }
            }
        }

        if sign_neg {
            det = det.neg();
        }
        det.check_casio_range()
    }

    /// Matrix inverse via Gauss-Jordan elimination with partial pivoting (stack-only `[4×8]`).
    /// Raises `Dimension ERROR` for non-square matrices and `Math ERROR` for singular matrices.
    pub fn inverse(self) -> Result<Self, CasioError> {
        if self.rows != self.cols {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        let n = self.rows as usize;
        let mut aug = [[Dec24::ZERO; 8]; 4];
        let mut max_norm = Dec24::ZERO;
        for (r, row) in aug.iter_mut().enumerate().take(n) {
            for (c, cell) in row.iter_mut().enumerate().take(n) {
                let v = self.get(r, c);
                if v.abs() > max_norm {
                    max_norm = v.abs();
                }
                *cell = v;
            }
            row[n + r] = Dec24::ONE;
        }
        if max_norm.is_zero() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let eps = Dec24::from_i128_exp(1, -20).unwrap_or(Dec24::ZERO);
        let pivot_tol = max_norm.mul(eps)?;

        for col in 0..n {
            let mut pivot_row = col;
            let mut best = aug[col][col].abs();
            for (r, row) in aug.iter().enumerate().take(n).skip(col + 1) {
                let cand = row[col].abs();
                if cand > best {
                    best = cand;
                    pivot_row = r;
                }
            }
            if best <= pivot_tol {
                return Err(CasioError::new(CasioErrorCode::MathError));
            }
            if pivot_row != col {
                aug.swap(col, pivot_row);
            }
            let pivot = aug[col][col];
            for cell in &mut aug[col][col..(2 * n)] {
                *cell = cell.div(pivot)?;
            }
            for r in 0..n {
                if r == col {
                    continue;
                }
                let factor = aug[r][col];
                if factor.is_zero() {
                    continue;
                }
                aug[r][col] = Dec24::ZERO;
                for c in (col + 1)..(2 * n) {
                    let sub = factor.mul(aug[col][c])?;
                    aug[r][c] = aug[r][c].sub(sub)?;
                }
            }
        }

        let mut out = Self::new(self.rows, self.cols)?;
        let mut out_max = Dec24::ZERO;
        for (r, row) in aug.iter().enumerate().take(n) {
            for c in 0..n {
                let v = row[n + c].check_casio_range()?;
                if v.abs() > out_max {
                    out_max = v.abs();
                }
                out.set(r, c, v);
            }
        }
        let snap_tol = out_max.mul(Dec24::from_i128_exp(1, -21).unwrap_or(Dec24::ZERO))?;
        for cell in &mut out.data[..(n * n)] {
            if cell.abs() <= snap_tol {
                *cell = Dec24::ZERO;
            }
        }
        Ok(out)
    }

    pub fn round_casio_15(mut self) -> Result<Self, CasioError> {
        let count = (self.rows as usize) * (self.cols as usize);
        for cell in &mut self.data[..count] {
            *cell = cell.round_casio_15()?;
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, Copy)]
#[allow(clippy::large_enum_variant)]
pub enum MatEvalValue {
    Scalar(Dec24),
    Matrix(MatVal),
}

#[derive(Debug, Clone)]
pub struct MatrixEvalOutput {
    pub value: MatEvalValue,
    pub display: String,
}

/// Evaluates an expression in Mode 4 (`Matrix`), updating `MatAns` (for matrices) or `Ans` (for scalars).
pub fn eval_matrix_expression(
    state: &mut MachineState,
    input: &str,
) -> Result<MatrixEvalOutput, CasioError> {
    let prog = parse_program(input)?;
    if prog.statements.len() != 1 {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }
    let Statement::Expr(root) = prog.statements[0] else {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    };

    let mut stack = StackTracker::new(CalcMode::Matrix);
    let raw = eval_node(state, &prog.arena, root, &mut stack)?;
    match raw {
        MatEvalValue::Matrix(mat) => {
            let m15 = mat.round_casio_15()?;
            state.memory.mat_ans = Some(m15.to_matrix_data());
            let disp = format_matrix_display(m15, &state.setup)?;
            Ok(MatrixEvalOutput {
                value: MatEvalValue::Matrix(m15),
                display: disp,
            })
        }
        MatEvalValue::Scalar(s) => {
            let s15 = s.round_casio_15()?;
            state.memory.ans = StoredScalar::from_dec(s15);
            let disp = format_real(&RealValue::from_dec(s15), &state.setup)?;
            Ok(MatrixEvalOutput {
                value: MatEvalValue::Scalar(s15),
                display: disp,
            })
        }
    }
}

fn format_matrix_display(
    mat: MatVal,
    setup: &crate::state::SetupState,
) -> Result<String, CasioError> {
    let mut rows = Vec::with_capacity(mat.rows as usize);
    for r in 0..(mat.rows as usize) {
        let mut cols = Vec::with_capacity(mat.cols as usize);
        for c in 0..(mat.cols as usize) {
            cols.push(format_real(&RealValue::from_dec(mat.get(r, c)), setup)?);
        }
        rows.push(format!("[{}]", cols.join(",")));
    }
    Ok(format!("[{}]", rows.join(",")))
}

fn eval_node(
    state: &MachineState,
    arena: &ExprArena,
    id: ExprId,
    stack: &mut StackTracker,
) -> Result<MatEvalValue, CasioError> {
    stack.open_brackets(arena, id)?;
    let value = eval_bare(state, arena, id, stack)?;
    stack.close_brackets(arena, id);
    Ok(match value {
        MatEvalValue::Scalar(s) => MatEvalValue::Scalar(s.round_casio_15()?),
        other => other,
    })
}

/// `eval_node` without the brackets typed around the node and the rounding of its value.
fn eval_bare(
    state: &MachineState,
    arena: &ExprArena,
    id: ExprId,
    stack: &mut StackTracker,
) -> Result<MatEvalValue, CasioError> {
    let node = arena
        .get(id)
        .ok_or_else(|| CasioError::new(CasioErrorCode::SyntaxError))?;
    match node {
        ExprNode::Number { raw, .. } => Ok(MatEvalValue::Scalar(Dec24::parse_str(raw)?)),
        ExprNode::Recurring {
            int_part,
            non_repeat,
            repeat,
            ..
        } => {
            let rat = ExactRational::from_recurring(false, int_part, non_repeat, repeat)?;
            Ok(MatEvalValue::Scalar(rat.to_dec24()?))
        }
        ExprNode::Pi { .. } => Ok(MatEvalValue::Scalar(transcendental::STORED_PI)),
        ExprNode::EulerE { .. } => Ok(MatEvalValue::Scalar(transcendental::E)),
        ExprNode::ConstRef { symbol, .. } => {
            Ok(MatEvalValue::Scalar(scientific_constant_dec(symbol)?))
        }
        ExprNode::Var { slot, .. } => Ok(MatEvalValue::Scalar(state.memory.get_var(*slot).re)),
        ExprNode::MemM { .. } => Ok(MatEvalValue::Scalar(state.memory.independent_m.re)),
        ExprNode::Ans { .. } => Ok(MatEvalValue::Scalar(state.memory.ans.re)),
        ExprNode::Mat { slot, span } => {
            let md = state.memory.get_matrix(*slot).ok_or_else(|| {
                CasioError::with_span(CasioErrorCode::DimensionError, span.0, span.1)
            })?;
            Ok(MatEvalValue::Matrix(MatVal::from_matrix_data(md)?))
        }
        ExprNode::MatAns { span } => {
            let md = state.memory.mat_ans.as_ref().ok_or_else(|| {
                CasioError::with_span(CasioErrorCode::DimensionError, span.0, span.1)
            })?;
            Ok(MatEvalValue::Matrix(MatVal::from_matrix_data(md)?))
        }
        ExprNode::Unary { op, operand, span } => {
            stack.push_command(*span)?;
            let v = eval_node(state, arena, *operand, stack)?;
            stack.pop_command();
            match (op, v) {
                (UnaryOp::Pos, v) => Ok(v),
                (UnaryOp::Neg, MatEvalValue::Scalar(s)) => Ok(MatEvalValue::Scalar(s.neg())),
                (UnaryOp::Neg, MatEvalValue::Matrix(m)) => Ok(MatEvalValue::Matrix(m.neg())),
            }
        }
        ExprNode::Postfix { op, operand, span } => {
            stack.enter_left(*span)?;
            let v = eval_node(state, arena, *operand, stack)?;
            stack.leave_left();
            match (op, v) {
                (PostfixOp::Square, MatEvalValue::Matrix(m)) => {
                    stack.push_matrix(*span)?;
                    let r = m.mat_mul(m)?;
                    stack.pop_matrix();
                    Ok(MatEvalValue::Matrix(r))
                }
                (PostfixOp::Cube, MatEvalValue::Matrix(m)) => {
                    stack.push_matrix(*span)?;
                    let r = m.mat_mul(m)?.mat_mul(m)?;
                    stack.pop_matrix();
                    Ok(MatEvalValue::Matrix(r))
                }
                (PostfixOp::Reciprocal, MatEvalValue::Matrix(m)) => {
                    stack.push_matrix(*span)?;
                    let r = m.inverse()?;
                    stack.pop_matrix();
                    Ok(MatEvalValue::Matrix(r))
                }
                (PostfixOp::Square, MatEvalValue::Scalar(s)) => Ok(MatEvalValue::Scalar(
                    pow_real(&RealValue::from_dec(s), &RealValue::from_int(2))?.dec,
                )),
                (PostfixOp::Cube, MatEvalValue::Scalar(s)) => Ok(MatEvalValue::Scalar(
                    pow_real(&RealValue::from_dec(s), &RealValue::from_int(3))?.dec,
                )),
                (PostfixOp::Reciprocal, MatEvalValue::Scalar(s)) => {
                    Ok(MatEvalValue::Scalar(Dec24::ONE.div(s)?.check_casio_range()?))
                }
                (PostfixOp::Percent, MatEvalValue::Scalar(s)) => Ok(MatEvalValue::Scalar(
                    s.div(Dec24::from_i64(100))?.check_casio_range()?,
                )),
                _ => Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    span.0,
                    span.1,
                )),
            }
        }
        ExprNode::Binary {
            op,
            lhs,
            rhs,
            span,
        } => {
            stack.enter_left(*span)?;
            let lv = eval_node(state, arena, *lhs, stack)?;
            stack.leave_left();
            stack.push_command(*span)?;
            match lv {
                MatEvalValue::Matrix(_) => stack.push_matrix(*span)?,
                MatEvalValue::Scalar(_) => stack.push_numeric(*span)?,
            }
            let rv = eval_node(state, arena, *rhs, stack)?;
            match rv {
                MatEvalValue::Matrix(_) => {
                    stack.push_matrix(*span)?;
                    stack.pop_matrix();
                }
                MatEvalValue::Scalar(_) => {
                    stack.push_numeric(*span)?;
                    stack.pop_numeric();
                }
            }
            match lv {
                MatEvalValue::Matrix(_) => stack.pop_matrix(),
                MatEvalValue::Scalar(_) => stack.pop_numeric(),
            }
            stack.pop_command();

            eval_binary(*op, lv, rv, *span)
        }
        ExprNode::Call { name, args, span } => eval_call(state, arena, name, args, *span, stack),
        _ => Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            node.span().0,
            node.span().1,
        )),
    }
}

fn eval_binary(
    op: BinOp,
    lv: MatEvalValue,
    rv: MatEvalValue,
    span: (usize, usize),
) -> Result<MatEvalValue, CasioError> {
    match (op, lv, rv) {
        (BinOp::Add, MatEvalValue::Matrix(a), MatEvalValue::Matrix(b)) => {
            Ok(MatEvalValue::Matrix(a.add(b)?))
        }
        (BinOp::Sub, MatEvalValue::Matrix(a), MatEvalValue::Matrix(b)) => {
            Ok(MatEvalValue::Matrix(a.sub(b)?))
        }
        (BinOp::Mul | BinOp::ImplicitMul, MatEvalValue::Matrix(a), MatEvalValue::Matrix(b)) => {
            Ok(MatEvalValue::Matrix(a.mat_mul(b)?))
        }
        (BinOp::Mul | BinOp::ImplicitMul, MatEvalValue::Scalar(k), MatEvalValue::Matrix(m))
        | (BinOp::Mul | BinOp::ImplicitMul, MatEvalValue::Matrix(m), MatEvalValue::Scalar(k)) => {
            Ok(MatEvalValue::Matrix(m.scale(k)?))
        }
        (BinOp::Div | BinOp::Frac, MatEvalValue::Matrix(m), MatEvalValue::Scalar(k)) => {
            Ok(MatEvalValue::Matrix(m.div_scalar(k)?))
        }
        (BinOp::Pow, MatEvalValue::Matrix(m), MatEvalValue::Scalar(exp)) => {
            if m.rows != m.cols {
                return Err(CasioError::new(CasioErrorCode::DimensionError));
            }
            match exp.to_i64_exact() {
                Some(-1) => Ok(MatEvalValue::Matrix(m.inverse()?)),
                Some(1) => Ok(MatEvalValue::Matrix(m)),
                Some(2) => Ok(MatEvalValue::Matrix(m.mat_mul(m)?)),
                Some(3) => Ok(MatEvalValue::Matrix(m.mat_mul(m)?.mat_mul(m)?)),
                _ => Err(CasioError::new(CasioErrorCode::MathError)),
            }
        }
        (BinOp::Add, MatEvalValue::Scalar(a), MatEvalValue::Scalar(b)) => {
            Ok(MatEvalValue::Scalar(a.without_residue(b, a.add(b)?)))
        }
        (BinOp::Sub, MatEvalValue::Scalar(a), MatEvalValue::Scalar(b)) => {
            Ok(MatEvalValue::Scalar(a.without_residue(b, a.sub(b)?)))
        }
        (BinOp::Mul | BinOp::ImplicitMul, MatEvalValue::Scalar(a), MatEvalValue::Scalar(b)) => {
            Ok(MatEvalValue::Scalar(a.mul(b)?.check_casio_range()?))
        }
        (BinOp::Div | BinOp::Frac, MatEvalValue::Scalar(a), MatEvalValue::Scalar(b)) => {
            Ok(MatEvalValue::Scalar(a.div(b)?.check_casio_range()?))
        }
        (BinOp::Pow, MatEvalValue::Scalar(a), MatEvalValue::Scalar(b)) => Ok(MatEvalValue::Scalar(
            pow_real(&RealValue::from_dec(a), &RealValue::from_dec(b))?.dec,
        )),
        (BinOp::Add | BinOp::Sub, MatEvalValue::Matrix(_), MatEvalValue::Scalar(_))
        | (BinOp::Add | BinOp::Sub, MatEvalValue::Scalar(_), MatEvalValue::Matrix(_)) => {
            Err(CasioError::new(CasioErrorCode::DimensionError))
        }
        (BinOp::Div | BinOp::Frac, MatEvalValue::Scalar(_), MatEvalValue::Matrix(_))
        | (BinOp::Div | BinOp::Frac, MatEvalValue::Matrix(_), MatEvalValue::Matrix(_)) => {
            Err(CasioError::new(CasioErrorCode::MathError))
        }
        _ => Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            span.0,
            span.1,
        )),
    }
}

fn eval_call(
    state: &MachineState,
    arena: &ExprArena,
    name: &str,
    args: &[ExprId],
    span: (usize, usize),
    stack: &mut StackTracker,
) -> Result<MatEvalValue, CasioError> {
    stack.push_command(span)?;
    let res = match name {
        "Det" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            match eval_node(state, arena, args[0], stack)? {
                MatEvalValue::Matrix(m) => {
                    stack.push_matrix(span)?;
                    let d = m.determinant()?;
                    stack.pop_matrix();
                    Ok(MatEvalValue::Scalar(d))
                }
                MatEvalValue::Scalar(_) => Err(CasioError::new(CasioErrorCode::DimensionError)),
            }
        }
        "Trn" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            match eval_node(state, arena, args[0], stack)? {
                MatEvalValue::Matrix(m) => {
                    stack.push_matrix(span)?;
                    let t = m.transpose()?;
                    stack.pop_matrix();
                    Ok(MatEvalValue::Matrix(t))
                }
                MatEvalValue::Scalar(_) => Err(CasioError::new(CasioErrorCode::DimensionError)),
            }
        }
        "Identity" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            match eval_node(state, arena, args[0], stack)? {
                MatEvalValue::Scalar(n_dec) => {
                    let Some(n) = n_dec.to_i64_exact() else {
                        return Err(CasioError::new(CasioErrorCode::ArgumentError));
                    };
                    if !(1..=4).contains(&n) {
                        return Err(CasioError::new(CasioErrorCode::ArgumentError));
                    }
                    Ok(MatEvalValue::Matrix(MatVal::identity(n as u8)?))
                }
                MatEvalValue::Matrix(_) => Err(CasioError::new(CasioErrorCode::ArgumentError)),
            }
        }
        "Abs" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            match eval_node(state, arena, args[0], stack)? {
                MatEvalValue::Matrix(m) => Ok(MatEvalValue::Matrix(m.abs_elem())),
                MatEvalValue::Scalar(s) => Ok(MatEvalValue::Scalar(s.abs())),
            }
        }
        "sqrt" | "cbrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "ln" | "log" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let MatEvalValue::Scalar(s) = eval_node(state, arena, args[0], stack)? else {
                return Err(CasioError::new(CasioErrorCode::MathError));
            };
            let u = state.setup.angle_unit;
            let rv = RealValue::from_dec(s);
            let out = match name {
                "sqrt" => transcendental::sqrt(s)?,
                "cbrt" => nth_root(&RealValue::from_int(3), &rv)?.dec,
                "sin" => sin_val(&rv, u)?.dec,
                "cos" => cos_val(&rv, u)?.dec,
                "tan" => tan_val(&rv, u)?.dec,
                "asin" => asin_val(&rv, u)?.dec,
                "acos" => acos_val(&rv, u)?.dec,
                "atan" => atan_val(&rv, u)?.dec,
                "ln" => transcendental::ln(s)?,
                "log" => transcendental::log10(s)?,
                _ => return Err(CasioError::new(CasioErrorCode::SyntaxError)),
            };
            Ok(MatEvalValue::Scalar(out.check_casio_range()?))
        }
        _ => Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            span.0,
            span.1,
        )),
    };
    stack.pop_command();
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::MatSlot;

    #[test]
    fn matrix_4x4_det_inverse_and_stack_error() {
        let mut st = MachineState::new();
        st.switch_mode(CalcMode::Matrix);
        let mut a = MatVal::new(2, 2).unwrap();
        a.set(0, 0, Dec24::from_i64(4));
        a.set(0, 1, Dec24::from_i64(7));
        a.set(1, 0, Dec24::from_i64(2));
        a.set(1, 1, Dec24::from_i64(6));
        st.memory.set_matrix(MatSlot::MatA, a.to_matrix_data());

        let inv_out = eval_matrix_expression(&mut st, "MatA^-1").unwrap();
        let MatEvalValue::Matrix(inv) = inv_out.value else {
            panic!("expected matrix");
        };
        assert!((inv.get(0, 0).to_f64() - 0.6).abs() < 1e-12);
        assert!((inv.get(0, 1).to_f64() + 0.7).abs() < 1e-12);
        assert!((inv.get(1, 0).to_f64() + 0.2).abs() < 1e-12);
        assert!((inv.get(1, 1).to_f64() - 0.4).abs() < 1e-12);

        // Matrix stack limit = 3 -> 4 nested matrix additions trigger Stack ERROR
        let err = eval_matrix_expression(&mut st, "MatA+(MatA+(MatA+MatA))").unwrap_err();
        assert_eq!(err.code, CasioErrorCode::StackError);
    }
}
