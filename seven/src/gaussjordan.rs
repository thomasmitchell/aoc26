use std::collections::HashMap;
use std::cmp;

pub struct Coefficient {
    label: String,
    value: f32,
}

impl Coefficient {
    pub fn new(label: String, value: f32) -> Self {
        Self{label: label, value: value}
    }
}

pub struct GaussJordanEquation {
    lhs: Vec<Coefficient>,
    rhs: Vec<f32>,
}

impl GaussJordanEquation {
    pub fn new(lhs: Vec<Coefficient>, rhs: Vec<f32>) -> Self {
        Self{lhs: lhs, rhs: rhs}
    }
}

pub struct GaussJordanMatrix {
    keys: HashMap<String, usize>,
    equations: Vec<GaussJordanEquation>,
    rhs_len: usize,
}

impl GaussJordanMatrix {
    pub fn new(rhs_len: usize) -> Self {
        Self{
            keys: HashMap::new(),
            equations: Vec::new(),
            rhs_len: rhs_len,
        }
    }

    pub fn add_equation(&mut self, eq: GaussJordanEquation) {
        if eq.rhs.len() != self.rhs_len {
            panic!("rhs_len did not match given equation")
        }
        for coeff in &eq.lhs {
            if self.keys.contains_key(&coeff.label) {
                continue
            }

            self.keys.insert(coeff.label.clone(), self.keys.len());
        }

        self.equations.push(eq);
    }

    fn build_matrix(&mut self) -> Vec<Vec<f32>> {
        let mut matrix = Vec::new();
        for eq in self.equations.iter_mut() {
            let mut row = Vec::new();
            for _ in 0..self.keys.len() {
                row.push(0.0);
            }

            row.append(&mut eq.rhs);

            for coeff in eq.lhs.iter_mut() {
                row[self.keys[&coeff.label]] = coeff.value;
            }

            matrix.push(row);
        }

        matrix
    }

    //this certainly has floating point precision bugs for the general case
    pub fn solve(&mut self) -> HashMap<String, Vec<f32>> {
        let mut matrix = self.build_matrix();
        //handle overdetermined matrix
        let num_calced_rows = cmp::min(matrix.len(), self.equations.len());

        for row_idx in 0..num_calced_rows {
            //each row's first nonzero column should be left-er than any
            //following row's first nonzero column
            (&mut matrix[row_idx..]).sort_by_cached_key(|row| {
                Self::first_nonzero_col_idx(row).unwrap_or(usize::MAX)
            });

            let cur_col_idx = match Self::first_nonzero_col_idx(&matrix[row_idx]) {
                Some(cur_col_idx) => cur_col_idx,
                None => { continue }
            };
            
            //Normalize the target first nonzero column to 1 by dividing the entire
            //equation by the value of that column
            let target_row_divisor = matrix[row_idx][cur_col_idx].clone();
            for num in matrix[row_idx].iter_mut() {
                *num /= target_row_divisor;
            }

            //Make every other row's target column zero by subtracting a scaled version
            // of current row
            let (rows_before, rows_cur_and_after) = matrix.split_at_mut(row_idx);
            let (cur_row, rows_after) = rows_cur_and_after.split_at_mut(1);
            for row in rows_before.iter_mut().chain(rows_after.iter_mut()) {
                let multiplicand = row[cur_col_idx];
                for (column_idx, coeff) in row.iter_mut().enumerate() {
                    *coeff -= cur_row[0][column_idx] * multiplicand;
                }
            }
        }

        self.extract_solutions_from_matrix(&matrix)
    }

    fn first_nonzero_col_idx(row: &Vec<f32>) -> Option<usize> {
        match row.iter()
            .enumerate()
            .find(|(_, v)| **v != 0.0) {
            Some((col, _)) => Some(col),
            None => None,
        }
    }

    fn extract_solutions_from_matrix(&self, matrix: &Vec<Vec<f32>>) -> HashMap<String, Vec<f32>> {
        //collect solved values into hashmap
        let mut ret = HashMap::new();

        let mut reverse_key_lookup = Vec::with_capacity(self.keys.len());
        reverse_key_lookup.resize(self.keys.len(), "".to_string());
        for (key, val) in &self.keys {
            reverse_key_lookup[*val] = key.clone();
        }

        let num_lhs_cols = self.keys.len();
        'outer: for row in matrix.iter() {
            let col_idx = match Self::first_nonzero_col_idx(row) {
                Some(col_idx) => col_idx,
                None => { continue },
            };

            for (_, col) in row.iter()
                .take(self.keys.len())
                .enumerate()
                .filter(|(i, _)| *i != col_idx) {
                if *col != 0.0 {
                    continue 'outer
                }
            }

            let rhs = row[num_lhs_cols..].to_vec();
            ret.insert(reverse_key_lookup[col_idx].clone(),rhs);
        }

        ret
    }
}

