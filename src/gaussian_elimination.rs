pub struct GaussianElimination;

impl GaussianElimination {
    /// Get the index of the leading 1.
    fn leading_one(y: &Vec<bool>) -> usize {
        y.iter().position(|x| *x).unwrap_or(y.len())
    }
    /// There is no solution if there is a `0 = 1` line.
    fn no_solution(a: &Vec<Vec<bool>>) -> bool {
        a.iter().any(|x| Self::leading_one(x) == x.len() - 1)
    }
    /// Performs `x - y` on `bool`.
    fn sub(x: &Vec<bool>, y: &Vec<bool>) -> Vec<bool> {
        x.into_iter()
            .zip(y.into_iter())
            .map(|(xi, yi)| *xi ^ *yi)
            .collect()
    }
    /// Used when reducing `a` to echelon form.
    fn row_ops(a: &mut Vec<Vec<bool>>) -> bool {
        let n = a.len();
        let mut visited = vec![false; n];
        for i in 0..n {
            if visited[i] {
                continue;
            }
            let li = Self::leading_one(&a[i]);
            if li >= a[i].len() - 1 {
                continue;
            }
            for j in i + 1..n {
                if li != Self::leading_one(&a[j]) {
                    break;
                }
                a[j] = Self::sub(&a[j], &a[i]);
                visited[j] = true;
            }
        }
        visited.iter().any(|x| *x)
    }
    fn to_reduce_echelon_form(a: &mut Vec<Vec<bool>>) {
        let n = a.len();
        for i in (0..n).rev() {
            let li = Self::leading_one(&a[i]);
            for j in (0..i).rev() {
                if a[j][li] {
                    a[j] = Self::sub(&a[j], &a[i]);
                }
            }
        }
    }
    fn remove_zero_lines(a: Vec<Vec<bool>>) -> Vec<Vec<bool>> {
        a.into_iter()
            .filter(|x| Self::leading_one(&x) != x.len())
            .collect()
    }
    /// Get the result from reduce echelon form.
    fn get_result(a: Vec<Vec<bool>>) -> Vec<bool> {
        let n = a[0].len() - 1;
        let mut x = vec![false; n];
        for a_elem in a {
            x[Self::leading_one(&a_elem)] = *a_elem.last().unwrap();
        }
        x
    }
    /// Run the algorithm.
    pub fn run(y: Vec<bool>, mut a: Vec<Vec<bool>>) -> Option<Vec<bool>> {
        let n = a[0].len();
        for (i, yi) in y.iter().enumerate() {
            a[i].push(*yi);
        }
        // Reduce to echelon form.
        loop {
            if Self::no_solution(&a) {
                return None;
            }
            a.sort_by(|a, b| (Self::leading_one(a)).cmp(&Self::leading_one(b)));
            if !Self::row_ops(&mut a) {
                break;
            }
        }
        a = Self::remove_zero_lines(a);
        if a.is_empty() {
            return Some(vec![false; n]);
        }
        Self::to_reduce_echelon_form(&mut a);
        Some(Self::get_result(a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_row_ops() {
        let mut a = vec![
            vec![true, false, true, false, true],
            vec![true, false, true, false, false],
            vec![false, true, true, true, false],
            vec![false, false, false, true, true],
            vec![false, false, false, true, true],
        ];
        GaussianElimination::row_ops(&mut a);
        assert_eq!(
            a,
            [
                vec![true, false, true, false, true],
                vec![false, false, false, false, true],
                vec![false, true, true, true, false],
                vec![false, false, false, true, true],
                vec![false, false, false, false, false],
            ]
        );
    }

    #[test]
    fn test_reduced_echelon() {
        let mut a = vec![
            vec![true, false, true, false, true],
            vec![false, true, true, false, false],
            vec![false, false, true, true, false],
            vec![false, false, false, true, true],
        ];
        GaussianElimination::to_reduce_echelon_form(&mut a);
        assert_eq!(
            a,
            [
                vec![true, false, false, false, false],
                vec![false, true, false, false, true],
                vec![false, false, true, false, true],
                vec![false, false, false, true, true]
            ]
        );
    }

    #[test]
    fn test_full_empty() {
        assert_eq!(
            GaussianElimination::run(vec![false; 4], vec![vec![true; 4]; 4]),
            Some(vec![false; 4])
        );
    }

    #[test]
    fn test_full_1() {
        assert_eq!(
            GaussianElimination::run(
                vec![true, false, false, true],
                vec![
                    vec![true, false, true, false],
                    vec![false, true, true, false],
                    vec![false, false, true, true],
                    vec![false, false, false, true]
                ]
            ),
            Some(vec![false, true, true, true])
        );
    }

    #[test]
    fn test_full_2() {
        assert_eq!(
            GaussianElimination::run(
                vec![false, true],
                vec![vec![true, false, true], vec![false, true, true]]
            ),
            Some(vec![false, true, false])
        );
    }

    #[test]
    fn test_full_3() {
        assert_eq!(
            GaussianElimination::run(
                vec![true, false, false, true, true],
                vec![
                    vec![true, false, true, false],
                    vec![true, false, true, false],
                    vec![false, true, true, true],
                    vec![false, false, false, true],
                    vec![false, false, false, true],
                ]
            ),
            None
        );
    }

    #[test]
    fn test_full_4() {
        assert_eq!(
            GaussianElimination::run(
                vec![true, false, false, true, true],
                vec![
                    vec![true, false, true, false],
                    vec![false, true, true, true],
                    vec![false, false, true, true],
                    vec![true, true, false, true],
                    vec![false, false, false, true],
                ]
            ),
            Some(vec![false, false, true, true])
        );
    }
}
