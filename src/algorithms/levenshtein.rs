//! Levenshtein distance
use crate::{Algorithm, Result};
use alloc::vec::Vec;

/// [Levenshtein distance] is an edit distance between two sequences.
///
/// It is the minimum number of single-character edits (insertions, deletions or substitutions)
/// required to change one word into the other.
///
/// See also [`DamerauLevenshtein`](crate::DamerauLevenshtein) which is an extended
/// version of this algorithm that also includes transpositions.
///
/// [Levenshtein distance]: https://en.wikipedia.org/wiki/Levenshtein_distance
pub struct Levenshtein {
    /// The cost of removing a character.
    pub del_cost: usize,

    /// The cost of adding a new character.
    pub ins_cost: usize,

    /// The cost of replacing a character with another one.
    pub sub_cost: usize,
}

impl Default for Levenshtein {
    fn default() -> Self {
        Self {
            del_cost: 1,
            ins_cost: 1,
            sub_cost: 1,
        }
    }
}

impl Algorithm<usize> for Levenshtein {
    fn for_iter<C, E>(&self, s1: C, s2: C) -> Result<usize>
    where
        C: Iterator<Item = E>,
        E: Eq,
    {
        let s1: Vec<E> = s1.collect();
        let l1 = s1.len();

        // The distance from each prefix of `s1` to the already processed part of `s2`.
        let mut cache: Vec<usize> = (1..=l1).map(|i1| i1 * self.del_cost).collect();
        let mut l2 = 0;
        for c2 in s2 {
            let mut diagonal = l2 * self.ins_cost;
            l2 += 1;
            let mut left = l2 * self.ins_cost;

            for (c1, cell) in s1.iter().zip(cache.iter_mut()) {
                let sub_cost = if c1 == &c2 { 0 } else { self.sub_cost };
                let dist = (diagonal + sub_cost)
                    .min(left + self.del_cost)
                    .min(*cell + self.ins_cost);
                diagonal = *cell;
                left = dist;
                *cell = dist;
            }
        }

        // Replacing a character is never more expensive than removing it and adding another one.
        let common = l1.min(l2);
        let max = common * self.sub_cost.min(self.del_cost + self.ins_cost)
            + (l1 - common) * self.del_cost
            + (l2 - common) * self.ins_cost;
        Result {
            abs: cache.last().copied().unwrap_or(l2 * self.ins_cost),
            is_distance: true,
            max,
            len1: l1,
            len2: l2,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::str::levenshtein;
    use crate::{Algorithm, Levenshtein};
    use assert2::assert;
    use proptest::prelude::*;
    use rstest::rstest;

    #[rstest]
    #[case("", "", 0)]
    #[case("", "\0", 1)]
    #[case("", "abc", 3)]
    #[case("abc", "", 3)]
    #[case("sitting", "sitting", 0)]
    #[case("sitting", "kitten", 3)]
    #[case("example", "samples", 3)]
    #[case("distance", "difference", 5)]
    #[case("test", "text", 1)]
    #[case("test", "tset", 2)]
    #[case("test", "qwe", 4)]
    #[case("test", "testit", 2)]
    #[case("test", "tesst", 1)]
    #[case("test", "tet", 1)]
    // parity with levenshtein-rs
    #[case("sitting", "kitten", 3)]
    #[case("gumbo", "gambol", 2)]
    #[case("saturday", "sunday", 3)]
    #[case("a", "b", 1)]
    #[case("ab", "ac", 1)]
    #[case("ac", "bc", 1)]
    #[case("abc", "axc", 1)]
    #[case("xabxcdxxefxgx", "1ab2cd34ef5g6", 6)]
    #[case("xabxcdxxefxgx", "abcdefg", 6)]
    #[case("javawasneat", "scalaisgreat", 7)]
    #[case("example", "samples", 3)]
    #[case("sturgeon", "urgently", 6)]
    #[case("levenshtein", "frankenstein", 6)]
    #[case("distance", "difference", 5)]
    #[case("kitten", "sitting", 3)]
    #[case("Tier", "Tor", 2)]
    fn function_str(#[case] s1: &str, #[case] s2: &str, #[case] exp: usize) {
        assert!(levenshtein(s1, s2) == exp);
    }

    #[rstest]
    #[case("", "", 0)]
    #[case("", "abc", 9)]
    #[case("abc", "", 6)]
    #[case("abc", "abc", 0)]
    #[case("a", "b", 4)]
    #[case("ab", "b", 2)]
    #[case("b", "ab", 3)]
    #[case("kitten", "sitting", 11)]
    #[case("sitting", "kitten", 10)]
    fn custom_costs(#[case] s1: &str, #[case] s2: &str, #[case] exp: usize) {
        let alg = Levenshtein {
            del_cost: 2,
            ins_cost: 3,
            sub_cost: 4,
        };
        assert!(alg.for_str(s1, s2).dist() == exp);
    }

    #[rstest]
    fn expensive_substitution() {
        let alg = Levenshtein {
            sub_cost: 10,
            ..Default::default()
        };
        let res = alg.for_str("test", "text");
        assert!(res.dist() == 2);
        assert!(res.sim() == 6);
        let res = alg.for_str("abc", "xyz");
        assert!(res.dist() == 6);
        assert!(res.nsim() == 0.);
    }

    proptest! {
        #[test]
        fn prop(s1 in ".*", s2 in ".*") {
            let res = levenshtein(&s1, &s2);
            let res2 = levenshtein(&s2, &s1);
            prop_assert_eq!(res, res2);
            prop_assert!(res <= s1.len() || res <= s2.len());
        }
    }
}
