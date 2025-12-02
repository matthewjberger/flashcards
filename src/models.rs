use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub id: Uuid,
    pub deck_id: Uuid,
    pub front: String,
    pub back: String,
    pub review_data: ReviewData,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Card {
    pub fn new(deck_id: Uuid, front: String, back: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            deck_id,
            front,
            back,
            review_data: ReviewData::default(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn is_due(&self) -> bool {
        self.review_data.next_review <= Utc::now()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReviewData {
    pub ease_factor: f64,
    pub interval: i64,
    pub repetitions: u32,
    pub next_review: DateTime<Utc>,
    pub last_reviewed: Option<DateTime<Utc>>,
    pub total_reviews: u32,
    pub correct_reviews: u32,
}

impl Default for ReviewData {
    fn default() -> Self {
        Self {
            ease_factor: 2.5,
            interval: 0,
            repetitions: 0,
            next_review: Utc::now(),
            last_reviewed: None,
            total_reviews: 0,
            correct_reviews: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewQuality {
    Again,
    Hard,
    Good,
    Easy,
}

impl ReviewQuality {
    pub fn to_score(self) -> u8 {
        match self {
            ReviewQuality::Again => 0,
            ReviewQuality::Hard => 2,
            ReviewQuality::Good => 3,
            ReviewQuality::Easy => 5,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Deck {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Deck {
    pub fn new(name: String, description: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name,
            description,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AppData {
    pub decks: Vec<Deck>,
    pub cards: Vec<Card>,
}

impl AppData {
    pub fn get_deck(&self, id: Uuid) -> Option<&Deck> {
        self.decks.iter().find(|deck| deck.id == id)
    }

    pub fn get_deck_mut(&mut self, id: Uuid) -> Option<&mut Deck> {
        self.decks.iter_mut().find(|deck| deck.id == id)
    }

    pub fn get_cards_for_deck(&self, deck_id: Uuid) -> Vec<&Card> {
        self.cards
            .iter()
            .filter(|card| card.deck_id == deck_id)
            .collect()
    }

    pub fn get_due_cards_for_deck(&self, deck_id: Uuid) -> Vec<&Card> {
        self.cards
            .iter()
            .filter(|card| card.deck_id == deck_id && card.is_due())
            .collect()
    }

    pub fn get_card_mut(&mut self, id: Uuid) -> Option<&mut Card> {
        self.cards.iter_mut().find(|card| card.id == id)
    }

    pub fn add_deck(&mut self, deck: Deck) {
        self.decks.push(deck);
    }

    pub fn add_card(&mut self, card: Card) {
        self.cards.push(card);
    }

    pub fn delete_deck(&mut self, id: Uuid) {
        self.decks.retain(|deck| deck.id != id);
        self.cards.retain(|card| card.deck_id != id);
    }

    pub fn delete_card(&mut self, id: Uuid) {
        self.cards.retain(|card| card.id != id);
    }

    pub fn deck_stats(&self, deck_id: Uuid) -> DeckStats {
        let cards = self.get_cards_for_deck(deck_id);
        let total = cards.len();
        let due = cards.iter().filter(|card| card.is_due()).count();
        let new = cards
            .iter()
            .filter(|card| card.review_data.repetitions == 0)
            .count();
        let learning = cards
            .iter()
            .filter(|card| {
                card.review_data.repetitions > 0 && card.review_data.interval < 21
            })
            .count();
        let mature = cards
            .iter()
            .filter(|card| card.review_data.interval >= 21)
            .count();

        DeckStats {
            total,
            due,
            new,
            learning,
            mature,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeckStats {
    pub total: usize,
    pub due: usize,
    pub new: usize,
    pub learning: usize,
    pub mature: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StudySessionStats {
    pub cards_reviewed: u32,
    pub again_count: u32,
    pub hard_count: u32,
    pub good_count: u32,
    pub easy_count: u32,
}

impl StudySessionStats {
    pub fn record_review(&mut self, quality: ReviewQuality) {
        self.cards_reviewed += 1;
        match quality {
            ReviewQuality::Again => self.again_count += 1,
            ReviewQuality::Hard => self.hard_count += 1,
            ReviewQuality::Good => self.good_count += 1,
            ReviewQuality::Easy => self.easy_count += 1,
        }
    }

    pub fn accuracy_percentage(&self) -> f64 {
        if self.cards_reviewed == 0 {
            return 0.0;
        }
        let correct = self.good_count + self.easy_count;
        (correct as f64 / self.cards_reviewed as f64) * 100.0
    }
}
