pub fn solve1(input: &str) -> u32 {
    0
}

pub fn solve2(input: &str) -> u32 {
    0
}

#[allow(const_item_mutation)]
#[cfg(test)]
mod tests {
    use crate::day0_::{solve1, solve2};

    const EXAMPLE_INPUT: &'static str = r#""#;

    #[test]
    fn part1() {
        assert_eq!(solve1(EXAMPLE_INPUT), 0);
    }

    #[test]
    fn part2() {
        assert_eq!(solve2(EXAMPLE_INPUT), 0);
    }
}
