#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Suit {
    Spades,
    Hearts,
    Clubs,
    Diamonds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rank {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Card {
    Suited { suit: Suit, rank: Rank },
    SmallJoker,
    BigJoker,
}

impl Suit {
    pub const COUNT: usize = 4;
    pub const ALL: [Suit; Suit::COUNT] = [Suit::Spades, Suit::Hearts, Suit::Clubs, Suit::Diamonds];
}

impl Rank {
    pub const COUNT: usize = 13;
    pub const ALL: [Rank; Rank::COUNT] = [
        Rank::Two,
        Rank::Three,
        Rank::Four,
        Rank::Five,
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
        Rank::Queen,
        Rank::King,
        Rank::Ace,
    ];
}

impl Card {
    const SUITED_COUNT: usize = Suit::COUNT * Rank::COUNT;
    const SMALL_JOKER_INDEX: usize = Self::SUITED_COUNT;
    const BIG_JOKER_INDEX: usize = Self::SUITED_COUNT + 1;
    pub const COUNT: usize = Self::BIG_JOKER_INDEX + 1;

    pub fn points(self) -> u32 {
        match self {
            Card::Suited {
                rank: Rank::Five, ..
            } => 5,
            Card::Suited {
                rank: Rank::Ten | Rank::King,
                ..
            } => 10,
            _ => 0,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Card::Suited { suit, rank } => suit as usize * Rank::COUNT + rank as usize,
            Card::SmallJoker => Self::SMALL_JOKER_INDEX,
            Card::BigJoker => Self::BIG_JOKER_INDEX,
        }
    }

    pub fn from_index(i: usize) -> Option<Card> {
        match i {
            0..Self::SUITED_COUNT => Some(Card::Suited {
                suit: Suit::ALL[i / Rank::COUNT],
                rank: Rank::ALL[i % Rank::COUNT],
            }),
            Self::SMALL_JOKER_INDEX => Some(Card::SmallJoker),
            Self::BIG_JOKER_INDEX => Some(Card::BigJoker),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_round_trips() {
        for i in 0..Card::COUNT {
            let card = Card::from_index(i).expect("every index below COUNT is a card");
            assert_eq!(card.index(), i);
        }
        assert_eq!(Card::from_index(Card::COUNT), None);
    }

    #[test]
    fn jokers_come_last() {
        assert_eq!(Card::SmallJoker.index(), 52);
        assert_eq!(Card::BigJoker.index(), 53);
    }

    #[test]
    fn one_deck_has_100_points() {
        let total: u32 = (0..Card::COUNT)
            .map(|i| Card::from_index(i).unwrap().points())
            .sum();
        assert_eq!(total, 100);
    }

    #[test]
    fn all_arrays_match_declaration_order() {
        for (i, suit) in Suit::ALL.into_iter().enumerate() {
            assert_eq!(suit as usize, i);
        }
        for (i, rank) in Rank::ALL.into_iter().enumerate() {
            assert_eq!(rank as usize, i);
        }
    }
}
