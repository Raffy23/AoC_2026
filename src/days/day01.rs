use ahash::{HashMap, HashMapExt as _};

pub fn solve1(input: &str) -> u32 {
    let vec = collect(input);
    let vec = &vec[vec.len() - 3..vec.len()];

    vec[0].0 * vec[1].0 * vec[2].0
}

pub fn solve2(input: &str) -> u32 {
    let vec = collect(input);

    vec[0].0 * vec[1].0 * vec[2].0
}

#[inline]
fn collect(input: &str) -> Vec<(u32, u32)> {
    let mut map = HashMap::with_capacity(512);

    for number in input.split_ascii_whitespace() {
        map.entry(u32::from_str_radix(number, 10).unwrap())
            .and_modify(|e| {
                *e += 1;
            })
            .or_insert(1);
    }

    let mut vec = map.into_iter().collect::<Vec<_>>();
    vec.sort_by_key(|(_, v)| *v);

    vec
}

/// Solves only specific day inputs where the values are between `MIN` and `MAX`.
/// This function shouldn't be used for the generalized problem, due to the exessive memory requirements for sparse data
pub fn solve_unsafe<F>(input: &str, min: usize, max: usize, init: u16, cmp: F) -> u32
where
    F: Fn(u16, u16) -> bool,
{
    assert!(min < max);

    let mut c = vec![0_u16; max + 1];
    for n in input.split_ascii_whitespace() {
        let n = u16::from_str_radix(n, 10).unwrap();
        c[n as usize] += 1;
    }

    // We are only interested in ordered top 3 results
    let mut top = [(0, init), (0, init), (0, init)];
    for i in min..(max + 1) {
        let v = c[i];
        if v == 0 {
            continue;
        }

        if cmp(v, top[0].1) {
            top[2] = top[1];
            top[1] = top[0];
            top[0] = (i, v);
        } else if cmp(v, top[1].1) {
            top[2] = top[1];
            top[1] = (i, v);
        } else if cmp(v, top[2].1) {
            top[2] = (i, v);
        }
    }

    (top[0].0 * top[1].0 * top[2].0) as u32
}

#[allow(const_item_mutation)]
#[cfg(test)]
mod tests {
    use crate::day01::{solve_unsafe, solve1, solve2};

    const EXAMPLE_INPUT: &'static str = r#"57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76
"#;

    #[test]
    fn part1() {
        assert_eq!(solve1(EXAMPLE_INPUT), 186276);
    }

    #[test]
    fn part1_unsafe() {
        assert_eq!(solve_unsafe(EXAMPLE_INPUT, 0, 100, 0, |a, b| a > b), 186276);
    }

    #[test]
    fn part2() {
        assert_eq!(solve2(EXAMPLE_INPUT), 193050);
    }

    #[test]
    fn part2_unsafe() {
        assert_eq!(
            solve_unsafe(EXAMPLE_INPUT, 0, 100, u16::MAX, |a, b| a < b),
            193050
        );
    }
}
