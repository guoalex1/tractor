use crate::card::Card;

/// Multiset of cards
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CardSet {
    counts: [u8; Card::COUNT],
}

impl CardSet {
    pub fn new() -> Self {
        CardSet {
            counts: [0; Card::COUNT],
        }
    }

    pub fn count(&self, card: Card) -> u8 {
        self.counts[card.index()]
    }

    pub fn add(&mut self, card: Card) {
        self.counts[card.index()] += 1;
    }

    pub fn remove(&mut self, card: Card) -> Result<(), CardNotInSet> {
        let count = &mut self.counts[card.index()];
        if *count == 0 {
            return Err(CardNotInSet(card));
        }

        *count -= 1;
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.counts.iter().map(|&count| usize::from(count)).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = (Card, u8)> {
        self.counts
            .iter()
            .enumerate()
            .filter(|&(_, &n)| n > 0)
            .map(|(i, &n)| (Card::from_index(i).expect("index is below Card::COUNT"), n))
    }

    pub fn contains(&self, other: &CardSet) -> bool {
        self.counts
            .iter()
            .zip(other.counts.iter())
            .all(|(x, y)| x >= y)
    }
}

impl Default for CardSet {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardNotInSet(pub Card);

impl FromIterator<Card> for CardSet {
    fn from_iter<I: IntoIterator<Item = Card>>(iter: I) -> Self {
        let mut set = CardSet::new();
        for card in iter {
            set.add(card);
        }
        set
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{Rank, Suit};

    const ACE_SPADES: Card = Card::Suited {
        suit: Suit::Spades,
        rank: Rank::Ace,
    };
    const TEN_HEARTS: Card = Card::Suited {
        suit: Suit::Hearts,
        rank: Rank::Ten,
    };

    #[test]
    fn new_set_is_empty() {
        let set = CardSet::new();
        assert!(set.is_empty());
        assert_eq!(set.len(), 0);
        assert_eq!(set.count(ACE_SPADES), 0);
    }

    #[test]
    fn add_and_remove_track_counts() {
        let mut set = CardSet::new();
        set.add(ACE_SPADES);
        set.add(ACE_SPADES);
        set.add(Card::BigJoker);
        assert_eq!(set.count(ACE_SPADES), 2);
        assert_eq!(set.len(), 3);

        assert_eq!(set.remove(ACE_SPADES), Ok(()));
        assert_eq!(set.count(ACE_SPADES), 1);
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn removing_a_missing_card_fails_and_changes_nothing() {
        let mut set: CardSet = [ACE_SPADES].into_iter().collect();
        let before = set;
        assert_eq!(set.remove(TEN_HEARTS), Err(CardNotInSet(TEN_HEARTS)));
        assert_eq!(set, before);
    }

    #[test]
    fn iter_yields_only_held_cards_in_index_order() {
        let set: CardSet = [Card::BigJoker, ACE_SPADES, ACE_SPADES]
            .into_iter()
            .collect();
        let entries: Vec<(Card, u8)> = set.iter().collect();
        assert_eq!(entries, vec![(ACE_SPADES, 2), (Card::BigJoker, 1)]);
    }

    #[test]
    fn contains_is_multiset_inclusion() {
        let big: CardSet = [ACE_SPADES, ACE_SPADES, TEN_HEARTS].into_iter().collect();
        let pair: CardSet = [ACE_SPADES, ACE_SPADES].into_iter().collect();
        let triple: CardSet = [ACE_SPADES, ACE_SPADES, ACE_SPADES].into_iter().collect();
        assert!(big.contains(&pair));
        assert!(!big.contains(&triple));
        assert!(big.contains(&CardSet::new()));
    }
}
