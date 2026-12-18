//! Small, bounded decimal expressions. No code evaluation or external workbook links.
use super::*;
use rust_decimal::Decimal as D;
type Cell = (usize, usize);
struct Sheet<'a> {
    data: &'a [Vec<String>],
    cache: BTreeMap<Cell, D>,
    visiting: Vec<Cell>,
}
pub(super) fn resolve(data: &[Vec<String>]) -> R<Vec<Vec<String>>> {
    let mut sheet = Sheet {
        data,
        cache: BTreeMap::new(),
        visiting: vec![],
    };
    let mut out = data.to_owned();
    for (i, row) in out.iter_mut().enumerate() {
        for (j, s) in row.iter_mut().enumerate() {
            resolve_cell(&mut sheet, (i, j), s)?;
        }
    }
    Ok(out)
}
fn expression(raw: &str) -> Option<&str> {
    raw.trim().strip_prefix('=')
}
fn resolve_cell(sheet: &mut Sheet, (i, j): Cell, s: &mut String) -> R<()> {
    if expression(s).is_some() {
        *s = sheet
            .cell((i, j))
            .map_err(|msg| format!("{}{} / {msg}", (b'A' + j as u8) as char, i + 1))?
            .normalize()
            .to_string()
    }
    Ok(())
}
impl Sheet<'_> {
    fn cell(&mut self, id: Cell) -> R<D> {
        if let Some(&v) = self.cache.get(&id) {
            return Ok(v);
        }
        if self.visiting.len() >= 64 || self.visiting.contains(&id) {
            return Err("Circular or excessively deep reference".into());
        }
        let raw = self
            .data
            .get(id.0)
            .and_then(|r| r.get(id.1))
            .ok_or("Cell outside table")?
            .trim();
        self.visiting.push(id);
        let result = if let Some(s) = expression(raw) {
            evaluate(self, s)?
        } else if raw.is_empty() {
            D::ZERO
        } else {
            raw.parse().map_err(|_| "Expected a number")?
        };
        self.visiting.pop();
        self.cache.insert(id, result);
        Ok(result)
    }
}
struct Parser<'a, 'b> {
    rest: &'a str,
    sheet: &'a mut Sheet<'b>,
}
impl Parser<'_, '_> {
    fn eat(&mut self, c: char) -> bool {
        self.rest = self.rest.trim_start();
        if let Some(t) = self.rest.strip_prefix(c) {
            self.rest = t;
            return true;
        }
        false
    }
    fn token(&mut self, test: fn(char) -> bool) -> String {
        self.rest = self.rest.trim_start();
        let i = self.rest.find(|c| !test(c)).unwrap_or(self.rest.len());
        let (a, b) = self.rest.split_at(i);
        self.rest = b;
        a.to_uppercase()
    }
    fn addr(&mut self, name: &str) -> R<Cell> {
        if name.len() != 1 {
            return Err("Use A1 cell addresses".into());
        }
        let i = self
            .token(|c| c.is_ascii_digit())
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .filter(|&n| n < 500)
            .ok_or("Bad row")?;
        Ok((i, (name.as_bytes()[0] - b'A') as usize))
    }
    fn range(&mut self, name: &str) -> R<D> {
        let first = self.token(|c| c.is_ascii_alphabetic());
        let (a, b) = self.addr(&first)?;
        if !self.eat(':') {
            return Err("Use a range like B2:B8".into());
        }
        let last = self.token(|c| c.is_ascii_alphabetic());
        let (c, d) = self.addr(&last)?;
        if !self.eat(')') || a > c || b > d {
            return Err("Invalid range".into());
        }
        let mut values = Vec::new();
        for id in (a..=c).flat_map(|i| (b..=d).map(move |j| (i, j))) {
            values.push(self.sheet.cell(id)?)
        }
        let sum = || values.iter().try_fold(D::ZERO, |s, &v| s.checked_add(v));
        match name {
            "SUM" => sum(),
            "AVG" | "AVERAGE" => sum().and_then(|s| s.checked_div(D::from(values.len()))),
            "MIN" => values.into_iter().min(),
            "MAX" => values.into_iter().max(),
            _ => return Err("Use SUM, MIN, MAX or AVG".into()),
        }
        .ok_or("Decimal overflow".into())
    }
    fn atom(&mut self, depth: u8) -> R<D> {
        if depth > 48 {
            return Err("Formula nesting limit".into());
        }
        if self.eat('(') {
            let n = self.expr(0, depth + 1)?;
            return self.close(n);
        }
        if self.eat('-') {
            return self.atom(depth + 1).map(|n| -n);
        }
        let name = self.token(|c| c.is_ascii_alphabetic());
        if name.is_empty() {
            return self
                .token(|c| c.is_ascii_digit() || c == '.')
                .parse()
                .map_err(|_| "Expected number or reference".into());
        }
        if matches!(
            name.as_str(),
            "SIND" | "COSD" | "SIN" | "COS" | "SQRT" | "ABS"
        ) && self.eat('(')
        {
            let x = self.expr(0, depth + 1)?;
            return unary(&name, self.close(x)?);
        }
        if self.eat('(') {
            return self.range(&name);
        }
        let id = self.addr(&name)?;
        self.sheet.cell(id)
    }
    fn close(&mut self, n: D) -> R<D> {
        if self.eat(')') {
            Ok(n)
        } else {
            Err("Missing )".into())
        }
    }
    fn expr(&mut self, min: u8, depth: u8) -> R<D> {
        let mut n = self.atom(depth)?;
        while let Some((op, power)) = operator(self.rest, min) {
            self.rest = self.rest.trim_start();
            self.rest = &self.rest[1..];
            let rhs = self.expr(power + u8::from(op != '^'), depth + 1)?;
            n = compute(n, op, rhs).ok_or("Invalid exponent, division by zero or overflow")?;
        }
        Ok(n)
    }
}
fn compute(n: D, c: char, r: D) -> Option<D> {
    match c {
        '+' => n.checked_add(r),
        '-' => n.checked_sub(r),
        '*' => n.checked_mul(r),
        '/' => n.checked_div(r),
        '^' => {
            let k = i32::try_from(r).ok()?.checked_abs()?;
            if k > 128 || !r.fract().is_zero() {
                return None;
            }
            let p = (0..k).try_fold(D::ONE, |a, _| a.checked_mul(n))?;
            if r < D::ZERO {
                D::ONE.checked_div(p)
            } else {
                Some(p)
            }
        }
        _ => None,
    }
}

fn evaluate(sheet: &mut Sheet, s: &str) -> R<D> {
    let mut p = Parser { rest: s, sheet };
    let n = p.expr(0, 0)?;
    if !p.rest.trim().is_empty() {
        return Err("Unexpected formula text".into());
    }
    Ok(n)
}
fn operator(s: &str, min: u8) -> Option<(char, u8)> {
    let op = s.trim_start().chars().next()?;
    let power = match op {
        '+' | '-' => 1,
        '*' | '/' => 2,
        '^' => 3,
        _ => return None,
    };
    (power >= min).then_some((op, power))
}

fn unary(name: &str, x: D) -> R<D> {
    if name == "ABS" {
        return Ok(x.abs());
    }
    let n = f64::try_from(x).map_err(|_| "Outside function range")?;
    let result = match name {
        "SIN" => n.sin(),
        "COS" => n.cos(),
        "SIND" => n.to_radians().sin(),
        "COSD" => n.to_radians().cos(),
        _ => n.sqrt(),
    };
    D::try_from(result)
        .map(|v| v.round_dp(10))
        .map_err(|_| "Invalid function input".into())
}
