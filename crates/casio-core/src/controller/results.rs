//! What `=` shows after an editor: solutions, statistics, distributions, tables. Each result is a
//! row of pages that `▼`/`=` and `▲` step through.

use crate::controller::engine::{CalcEngine, sto_key_target};
use crate::controller::grids::ERROR_CELL;
use crate::controller::keymap::KeyAction;
use crate::controller::menu_fsm::{ResultPage, ScreenState};
use crate::controller::menus::STAT_TYPES;
use crate::formatter::{format_decimal, format_real};
use crate::kernel::dec24::Dec24;
use crate::kernel::exact_surd::RealValue;
use crate::modes::m01_calculate::{SpecialOutput, eval_solve};
use crate::modes::m02_complex::ComplexVal;
use crate::modes::m06_statistics::{StatType, compute_one_var, compute_regression, cross_sums};
use crate::modes::m07_distribution::{
    DistType, binomial_cd, binomial_pd, inverse_normal, normal_cd, normal_pd, poisson_cd,
    poisson_pd,
};
use crate::modes::m08_table::{TableCell, TableRow, generate_table};
use crate::modes::m09_equation_func::{
    ExactForms, ExtremumKind, PolySolution, SimulSolution, solve_polynomial, solve_simul,
};
use crate::modes::m10_inequality::{IneqOp, InequalitySolution, list_separator, solve_inequality};
use crate::modes::m12_ratio::solve_ratio;
use crate::state::{SetupState, StoredScalar};
use crate::types::{
    CasioError, CasioErrorCode, ComplexFormat, InputOutputFormat, NumberFormat, ScreenView,
    ValuesLayout, VarSlot,
};

/// Lines of small characters on one page of statistics.
const VALUE_ROWS: usize = 6;
/// Width of the screen and of a character in pixels. A wider result scrolls by `PAN_STEP`.
const SCREEN_WIDTH: usize = 192;
const CHAR_WIDTH: usize = 11;
const PAN_STEP: usize = 8;

fn page(heading: &[&str], text: String) -> ResultPage {
    ResultPage {
        view: ScreenView::Result {
            heading: heading.iter().map(|l| (*l).to_string()).collect(),
            text,
            pan: 0,
        },
        value: None,
        other_text: None,
    }
}

/// Characters a result takes up, a fraction as wide as its longer half.
fn result_chars(text: &str) -> usize {
    text.split(['<', '≤', '=', ',', ';'])
        .map(|part| match part.split_once('/') {
            Some((num, den)) => num.chars().count().max(den.chars().count()) + 1,
            None => part.chars().count() + 1,
        })
        .sum::<usize>()
        .saturating_sub(1)
}

fn max_pan(view: &ScreenView) -> usize {
    match view {
        ScreenView::Result { text, .. } => (result_chars(text) * CHAR_WIDTH)
            .saturating_sub(SCREEN_WIDTH)
            .div_ceil(PAN_STEP),
        _ => 0,
    }
}

impl CalcEngine {
    fn decimal(&self, value: Dec24) -> String {
        format_decimal(value, &self.state.setup).unwrap_or_else(|_| value.to_plain_string(10))
    }

    fn written(&self, value: &RealValue) -> String {
        format_real(value, &self.state.setup).unwrap_or_else(|_| value.dec.to_plain_string(10))
    }

    /// One real value below `heading`, exact when `value` is.
    fn value_page(&self, heading: &[&str], value: &RealValue) -> ResultPage {
        let text = self.written(value);
        let decimal = self.decimal(value.dec);
        ResultPage {
            value: Some(StoredScalar::from_dec(value.dec)),
            other_text: (decimal != text).then_some(decimal),
            ..page(heading, text)
        }
    }

    /// Shows `pages`. `screens` says the same in plain text, one value per line.
    fn show_pages(
        &mut self,
        screens: Vec<String>,
        pages: Vec<ResultPage>,
        primary_decimal: Option<f64>,
        back: ScreenState,
    ) {
        self.last_display = screens.first().cloned().unwrap_or_default();
        self.last_decimal = primary_decimal;
        self.showing_result = true;
        self.screen = ScreenState::MultiScreenResult {
            screens,
            pages,
            index: 0,
            primary_decimal,
            back: Box::new(back),
        };
    }

    pub(super) fn handle_result(
        &mut self,
        mut screen: ScreenState,
        key_id: &str,
        action: &KeyAction,
    ) {
        let ScreenState::MultiScreenResult {
            pages, index, back, ..
        } = &mut screen
        else {
            return;
        };
        let last = pages.len() - 1;
        if std::mem::take(&mut self.state.sto_active)
            && let Some(name) = sto_key_target(key_id)
        {
            if let Some(value) = pages[*index].value {
                self.set_variable(name, value);
            }
            self.screen = screen;
            return;
        }
        let solving = matches!(**back, ScreenState::SolvePrompt { .. });
        let statistics = matches!(pages[*index].view, ScreenView::Values { layout, .. } if layout != ValuesLayout::Bounds);
        let ends = match action {
            KeyAction::Ac => true,
            KeyAction::Execute => *index == last && !statistics,
            // ◀ is lit on statistics
            KeyAction::Left => statistics,
            _ => false,
        };
        if ends {
            self.showing_result = false;
            self.screen = if solving && matches!(action, KeyAction::Ac) {
                ScreenState::NormalInput
            } else {
                std::mem::replace(back, ScreenState::NormalInput)
            };
            if self.screen == ScreenState::NormalInput {
                self.editor.clear();
            }
            return;
        }
        let before = *index;
        match action {
            KeyAction::Down | KeyAction::Execute => *index = (*index + 1).min(last),
            KeyAction::Up => *index = index.saturating_sub(1),
            KeyAction::ToggleSto => self.state.sto_active = pages[before].value.is_some(),
            KeyAction::Left | KeyAction::Right | KeyAction::SdToggle => {
                let current = &mut pages[before];
                let limit = max_pan(&current.view);
                if let ScreenView::Result { text, pan, .. } = &mut current.view {
                    match action {
                        KeyAction::Left => *pan = pan.saturating_sub(1),
                        KeyAction::Right => *pan = (*pan + 1).min(limit),
                        _ => {
                            if let Some(other) = &mut current.other_text {
                                std::mem::swap(text, other);
                                *pan = 0;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        // A wide result is read from its start again
        if *index != before
            && let ScreenView::Result { pan, .. } = &mut pages[*index].view
        {
            *pan = 0;
        }
        self.screen = screen;
    }

    pub(super) fn solve_for(&mut self, seeds: &[(VarSlot, Dec24)], back: ScreenState) {
        let ScreenState::SolvePrompt { equation, idx, .. } = &back else {
            return;
        };
        let target = seeds[*idx].0;
        match eval_solve(&mut self.state, equation, Some(target), seeds) {
            Ok(out) => {
                let (root, residual) = match out.special {
                    Some(SpecialOutput::Solve { root, residual, .. }) => (root, residual),
                    _ => (out.value.dec, Dec24::ZERO),
                };
                let (value, residual) = (self.decimal(root), self.decimal(residual));
                let screens = vec![
                    format!("{} = {value}", target.name()),
                    format!("L - R = {residual}"),
                ];
                let solved = ResultPage {
                    view: ScreenView::Solved {
                        expression: equation.clone(),
                        name: target.name(),
                        value,
                        residual,
                    },
                    value: Some(StoredScalar::from_dec(root)),
                    other_text: None,
                };
                // The next `=` asks for the first variable again (manual p. 80, example 2)
                let mut back = back;
                if let ScreenState::SolvePrompt { idx, values, .. } = &mut back {
                    values[*idx] = root.to_plain_string(15);
                    *idx = 0;
                }
                self.show_pages(screens, vec![solved], Some(root.to_f64()), back);
            }
            Err(e) => self.enter_error(e),
        }
    }

    /// `=` on a finished editor.
    pub(super) fn solve_grid(&mut self, screen: ScreenState) {
        let solved = match &screen {
            ScreenState::EqnSimulGrid {
                unknowns, cells, ..
            } => self.solve_simul_grid(*unknowns, cells, &screen),
            ScreenState::EqnPolyGrid { degree, cells, .. } => {
                self.solve_poly_grid(*degree, cells, &screen)
            }
            ScreenState::IneqGrid {
                degree, op, cells, ..
            } => self.solve_ineq_grid(*degree, *op, cells, &screen),
            ScreenState::RatioGrid {
                ratio_type, cells, ..
            } => solve_ratio(
                &mut self.state,
                *ratio_type,
                &cells[0],
                &cells[1],
                &cells[2],
            )
            .map(|out| {
                let shown = self.value_page(&["X="], &out.value);
                let decimal = out.value.dec.to_f64();
                self.show_pages(
                    vec![out.display],
                    vec![shown],
                    Some(decimal),
                    screen.clone(),
                );
            }),
            ScreenState::DistParamForm {
                dist_type,
                x_list,
                values,
                ..
            } => self.calculate_distribution(*dist_type, x_list.as_deref(), values, &screen),
            ScreenState::TableRangeForm { fx, gx, values, .. } => {
                self.calculate_table(fx, gx.as_deref(), values)
            }
            _ => Ok(()),
        };
        if let Err(e) = solved {
            self.fail_on(screen, e);
        }
    }

    fn solve_simul_grid(
        &mut self,
        unknowns: usize,
        cells: &[String],
        editor: &ScreenState,
    ) -> Result<(), CasioError> {
        let matrix: Vec<Vec<Dec24>> = cells
            .chunks(unknowns + 1)
            .map(numbers)
            .collect::<Result<_, _>>()?;
        let values = match solve_simul(unknowns, &matrix)? {
            SimulSolution::Unique(values) => values,
            other => {
                let text = match other {
                    SimulSolution::NoSolution => "No Solution",
                    _ => "Infinite Sol",
                }
                .to_string();
                self.show_pages(
                    vec![text.clone()],
                    vec![page(&[], text)],
                    None,
                    editor.clone(),
                );
                return Ok(());
            }
        };
        let named = || ["x", "y", "z", "t"].into_iter().zip(&values);
        let screens = named()
            .map(|(name, v)| format!("{name} = {}", self.decimal(*v)))
            .collect();
        let pages = named()
            .map(|(name, v)| {
                self.value_page(&[&format!("{name}=")], &RealValue::recover_rational(*v))
            })
            .collect();
        self.show_pages(screens, pages, Some(values[0].to_f64()), editor.clone());
        Ok(())
    }

    fn solve_poly_grid(
        &mut self,
        degree: usize,
        cells: &[String],
        editor: &ScreenState,
    ) -> Result<(), CasioError> {
        let coeffs = numbers(cells)?;
        let sol = solve_polynomial(degree, &coeffs, self.state.setup.eqn_complex_roots)?;
        let real: Vec<Dec24> = sol
            .roots
            .iter()
            .filter(|z| z.is_real())
            .map(|z| z.re)
            .collect();
        let forms = ExactForms::new(&coeffs, &real);

        let equation = match degree {
            2 => "ax²+bx+c=0",
            3 => "ax³+bx²+cx+d=0",
            _ => "ax⁴+bx³+•••+e=0",
        };
        let single = sol.roots.len() == 1;
        let setup = &self.state.setup;
        let mut screens = Vec::new();
        let mut pages = Vec::new();
        for (i, z) in sol.roots.iter().enumerate() {
            let digit = ["₁", "₂", "₃", "₄"][i];
            let (line, name) = if single {
                ("x".to_string(), "x=".to_string())
            } else {
                (format!("x{}", i + 1), format!("x{digit}="))
            };
            screens.push(format!(
                "{line} = {}",
                complex_text(z, setup, "i", |v| self.decimal(v))
            ));
            pages.push(if z.is_real() {
                self.value_page(&[equation, &name], &forms.of(z.re))
            } else {
                let text = complex_text(z, setup, "𝑖", |v| self.written(&forms.of(v)));
                let decimal = complex_text(z, setup, "𝑖", |v| self.decimal(v));
                ResultPage {
                    value: Some(StoredScalar::from_complex_dec(z.re, z.im)),
                    other_text: (decimal != text).then_some(decimal),
                    ..page(&[equation, &name], text)
                }
            });
        }
        if sol.roots.is_empty() {
            screens.push("No Real Roots".to_string());
            pages.push(page(&[], "No Real Roots".to_string()));
        }
        for (name, heading, at) in turning_points(&sol) {
            for (axis, v) in [("x", at.0), ("y", at.1)] {
                screens.push(format!("{name} {axis} = {}", self.decimal(v)));
                let axis = format!("{axis}=");
                let lines: Vec<&str> = heading.iter().copied().chain([axis.as_str()]).collect();
                pages.push(self.value_page(&lines, &forms.of(v)));
            }
        }
        let primary = sol.roots.first().map(|z| z.re.to_f64());
        self.show_pages(screens, pages, primary, editor.clone());
        Ok(())
    }

    fn solve_ineq_grid(
        &mut self,
        degree: usize,
        op: IneqOp,
        cells: &[String],
        editor: &ScreenState,
    ) -> Result<(), CasioError> {
        let coeffs = numbers(cells)?;
        let sol = solve_inequality(degree, op, &coeffs, &self.state.setup)?;
        let ends = sol.end_points();
        let forms = ExactForms::new(&coeffs, &ends);
        let separator = list_separator(&self.state.setup);
        let shown = if sol.parts.is_empty() {
            page(&[], sol.display.clone())
        } else if self.state.setup.input_output != InputOutputFormat::MathIMathO {
            // Picture in the manual, p. 172
            let named = ('a'..='h').map(String::from).zip(ends);
            ResultPage {
                view: ScreenView::Values {
                    layout: ValuesLayout::Bounds,
                    heading: Some(pattern(&sol, separator)),
                    rows: named.map(|(name, v)| (name, self.decimal(v))).collect(),
                    page: 0,
                    pages: 1,
                },
                value: None,
                other_text: None,
            }
        } else {
            let text = sol.write(separator, |v| self.written(&forms.of(v)));
            ResultPage {
                other_text: (text != sol.display).then(|| sol.display.clone()),
                ..page(&[&pattern(&sol, separator)], text)
            }
        };
        self.show_pages(vec![sol.display], vec![shown], None, editor.clone());
        Ok(())
    }

    fn calculate_distribution(
        &mut self,
        dist_type: DistType,
        x_list: Option<&[String]>,
        values: &[String],
        form: &ScreenState,
    ) -> Result<(), CasioError> {
        let values = numbers(values)?;
        if let Some(items) = x_list {
            let probs: Vec<Option<Dec24>> = items
                .iter()
                .map(|x| {
                    let args: Vec<Dec24> = std::iter::once(Dec24::parse_str(x)?)
                        .chain(values.iter().copied())
                        .collect();
                    probability(dist_type, &args)
                })
                .map(Result::ok)
                .collect();
            self.showing_result = true;
            self.last_decimal = probs.first().copied().flatten().map(Dec24::to_f64);
            self.screen = ScreenState::DistListEditor {
                dist_type,
                items: items.to_vec(),
                probs: probs
                    .iter()
                    .map(|p| p.map(|p| p.to_plain_string(15)))
                    .collect(),
                row: 0,
                col: 0,
                top: 0,
                cell_editor: Default::default(),
            };
            self.last_display = self.all_result_screens().swap_remove(0);
            return Ok(());
        }
        let p = probability(dist_type, &values)?;
        self.state.memory.ans = StoredScalar::from_dec(p);
        let result = RealValue::from_dec(p);
        // Inverse Normal gives a value of x: 33-dist-inverse-normal-area-0.png
        let heading = if dist_type == DistType::InverseNormal {
            "xInv="
        } else {
            "p="
        };
        let shown = self.value_page(&[heading], &result);
        self.show_pages(
            vec![self.decimal(p)],
            vec![shown],
            Some(p.to_f64()),
            form.clone(),
        );
        Ok(())
    }

    fn calculate_table(
        &mut self,
        fx: &str,
        gx: Option<&str>,
        range: &[String; 3],
    ) -> Result<(), CasioError> {
        let range_values = numbers(range)?;
        let [start, end, step] = range_values[..] else {
            return Ok(());
        };
        let table = generate_table(&mut self.state, fx, gx, start, end, step)?;
        self.showing_result = true;
        self.last_decimal = None;
        self.screen = ScreenState::TableResult {
            fx: fx.to_string(),
            gx: gx.map(str::to_string),
            step: range[2].clone(),
            rows: table.rows,
            row: 0,
            col: 0,
            top: 0,
            cell_editor: Default::default(),
        };
        self.last_display = self.all_result_screens().swap_remove(0);
        Ok(())
    }

    pub(super) fn table_line(&self, row: &TableRow) -> String {
        let text = |cell: &TableCell| match cell {
            TableCell::Value(v) => self.decimal(*v),
            TableCell::Error => ERROR_CELL.to_string(),
        };
        let g = row.gx.as_ref().map(|g| format!(", {}", text(g)));
        format!(
            "x={} -> {}{}",
            self.decimal(row.x),
            text(&row.fx),
            g.unwrap_or_default()
        )
    }

    pub(super) fn list_line(&self, x: &str, p: Option<&String>) -> String {
        // Column P of the CASIO example (KB 07-distribution.md) keeps small values in plain
        // decimals, as Norm 2 does
        let mut setup = self.state.setup.clone();
        if setup.number_format == NumberFormat::Norm1 {
            setup.number_format = NumberFormat::Norm2;
        }
        let p = p
            .and_then(|p| format_decimal(Dec24::parse_str(p).ok()?, &setup).ok())
            .unwrap_or_else(|| ERROR_CELL.to_string());
        format!("{x}: {p}")
    }

    pub(super) fn execute_stat_calc(&mut self, regression: bool) {
        self.screen = ScreenState::NormalInput;
        if let Err(e) = self.calculate_statistics(regression) {
            self.enter_error(e);
        }
    }

    fn calculate_statistics(&mut self, regression: bool) -> Result<(), CasioError> {
        let Some(stat_type) = self.state.memory.stat_type else {
            return Ok(());
        };
        let column = |field: fn(&(String, String, String)) -> &String| {
            let rows = self.state.memory.stat_rows.iter();
            rows.map(|row| Dec24::parse_str(field(row)))
                .collect::<Result<Vec<_>, _>>()
        };
        let (xs, ys, fs) = (column(|r| &r.0)?, column(|r| &r.1)?, column(|r| &r.2)?);
        let freq_on = self.state.setup.stat_freq;
        let freq = freq_on.then_some(&fs[..]);

        // Label on the screen, name in plain text (`None`: not in the short list), value
        let mut rows: Vec<(&'static str, Option<&str>, Option<Dec24>)> = Vec::new();
        let mut heading = None;
        if regression {
            let fit = compute_regression(stat_type, &xs, &ys, freq, freq_on, None, None)?;
            heading = STAT_TYPES
                .iter()
                .find(|(t, _)| *t == stat_type)
                .map(|(_, label)| *label);
            rows.push(("a", Some("a"), Some(fit.a)));
            rows.push(("b", Some("b"), Some(fit.b)));
            for (name, value) in [("c", fit.c), ("r", fit.r)] {
                rows.extend(value.map(|v| (name, Some(name), Some(v))));
            }
        } else {
            let x = compute_one_var(&xs, freq, freq_on)?;
            rows.extend([
                ("x̄", Some("x̄"), Some(x.mean_x)),
                ("Σx", None, Some(x.sum_x)),
                ("Σx²", None, Some(x.sum_x2)),
                ("σ²x", None, Some(x.sigma2_x)),
                ("σx", None, Some(x.sigma_x)),
                ("s²x", None, x.s2_x),
                ("sx", None, x.s_x),
                ("n", Some("n"), Some(x.n)),
            ]);
            if stat_type == StatType::OneVar {
                rows.extend([
                    ("min(x)", Some("min(x)"), Some(x.min_x)),
                    ("Q₁", x.q1.and(Some("Q1")), x.q1),
                    ("Med", x.med.and(Some("Med")), x.med),
                    ("Q₃", x.q3.and(Some("Q3")), x.q3),
                    ("max(x)", Some("max(x)"), Some(x.max_x)),
                ]);
            } else {
                let y = compute_one_var(&ys, freq, freq_on)?;
                let [xy, x3, x2y, x4] = cross_sums(&xs, &ys, freq)?;
                rows.extend([
                    ("ȳ", Some("ȳ"), Some(y.mean_x)),
                    ("Σy", None, Some(y.sum_x)),
                    ("Σy²", None, Some(y.sum_x2)),
                    ("σ²y", None, Some(y.sigma2_x)),
                    ("σy", None, Some(y.sigma_x)),
                    ("s²y", None, y.s2_x),
                    ("sy", None, y.s_x),
                    ("Σxy", None, Some(xy)),
                    ("Σx³", None, Some(x3)),
                    ("Σx²y", None, Some(x2y)),
                    ("Σx⁴", None, Some(x4)),
                    ("min(x)", Some("min(x)"), Some(x.min_x)),
                    ("max(x)", Some("max(x)"), Some(x.max_x)),
                    ("min(y)", Some("min(y)"), Some(y.min_x)),
                    ("max(y)", Some("max(y)"), Some(y.max_x)),
                ]);
            }
        }

        let text = |v: &Option<Dec24>| v.map_or(ERROR_CELL.to_string(), |v| self.decimal(v));
        let screens = rows
            .iter()
            .filter_map(|(_, name, v)| Some(format!("{} = {}", (*name)?, text(v))))
            .collect();
        let pages = rows.len().div_ceil(VALUE_ROWS);
        let views = rows
            .chunks(VALUE_ROWS)
            .enumerate()
            .map(|(index, shown)| ResultPage {
                view: ScreenView::Values {
                    layout: if regression {
                        ValuesLayout::Formula
                    } else {
                        ValuesLayout::Plain
                    },
                    heading: heading.map(str::to_string),
                    rows: shown
                        .iter()
                        .map(|(label, _, v)| ((*label).to_string(), text(v)))
                        .collect(),
                    page: index,
                    pages,
                },
                value: None,
                other_text: None,
            })
            .collect();
        let primary = rows[0].2.map(Dec24::to_f64);
        self.show_pages(screens, views, primary, ScreenState::NormalInput);
        Ok(())
    }
}

fn numbers(cells: &[String]) -> Result<Vec<Dec24>, CasioError> {
    cells.iter().map(|c| Dec24::parse_str(c)).collect()
}

/// `2+3𝑖` or `r∠θ`, each part written by `part`.
fn complex_text(
    z: &ComplexVal,
    setup: &SetupState,
    unit: &str,
    part: impl Fn(Dec24) -> String,
) -> String {
    if z.is_real() {
        return part(z.re);
    }
    if setup.complex_format == ComplexFormat::Polar
        && let (Ok(r), Ok(theta)) = (z.abs_mod(), z.arg(setup.angle_unit))
    {
        return format!("{}∠{}", part(r), part(theta));
    }
    let size = z.im.abs();
    let im = if size == Dec24::ONE {
        String::new()
    } else {
        part(size)
    };
    let sign = match (z.im.is_negative(), z.re.is_zero()) {
        (true, _) => "-",
        (false, true) => "",
        (false, false) => "+",
    };
    let re = if z.re.is_zero() {
        String::new()
    } else {
        part(z.re)
    };
    format!("{re}{sign}{im}{unit}")
}

/// Vertex of a parabola, or the turning points of a cubic, each with its name in plain text and on
/// the screen.
type TurningPoint = (&'static str, &'static [&'static str], (Dec24, Dec24));

fn turning_points(sol: &PolySolution) -> Vec<TurningPoint> {
    const MAX: &[&str] = &["Local Max of", "y=ax³+bx²+cx+d"];
    const MIN: &[&str] = &["Local Min of", "y=ax³+bx²+cx+d"];
    let vertex = sol.quad_extremum.map(|e| {
        let heading: &[&str] = match e.kind {
            ExtremumKind::Minimum => &["Min of y=ax²+bx+c"],
            ExtremumKind::Maximum => &["Max of y=ax²+bx+c"],
        };
        (e.kind.as_str(), heading, (e.x, e.y))
    });
    let max = sol.local_max.map(|p| ("Local Max", MAX, (p.x, p.y)));
    let min = sol.local_min.map(|p| ("Local Min", MIN, (p.x, p.y)));
    [vertex, max, min].into_iter().flatten().collect()
}

/// Form of a solution set with letters for its end points: `x<a,b<x`.
fn pattern(sol: &InequalitySolution, separator: &str) -> String {
    let mut letters = 'a'..='h';
    sol.write(separator, |_| {
        letters.next().map_or(String::new(), String::from)
    })
}

/// `args` in the order of the form.
fn probability(dist_type: DistType, args: &[Dec24]) -> Result<Dec24, CasioError> {
    match (dist_type, args) {
        (DistType::NormalPd, &[x, sigma, mu]) => normal_pd(x, sigma, mu),
        (DistType::NormalCd, &[lower, upper, sigma, mu]) => normal_cd(lower, upper, sigma, mu),
        (DistType::InverseNormal, &[area, sigma, mu]) => inverse_normal(area, sigma, mu),
        (DistType::BinomialPd, &[x, n, p]) => binomial_pd(x, n, p),
        (DistType::BinomialCd, &[x, n, p]) => binomial_cd(x, n, p),
        (DistType::PoissonPd, &[x, lambda]) => poisson_pd(x, lambda),
        (DistType::PoissonCd, &[x, lambda]) => poisson_cd(x, lambda),
        _ => Err(CasioError::new(CasioErrorCode::ArgumentError)),
    }
}
