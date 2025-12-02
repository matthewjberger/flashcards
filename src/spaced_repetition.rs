use crate::models::{Card, ReviewData, ReviewQuality};
use chrono::{Duration, Utc};

pub fn review_card(card: &mut Card, quality: ReviewQuality) {
    let score = quality.to_score();
    let review_data = &mut card.review_data;

    review_data.total_reviews += 1;
    if score >= 3 {
        review_data.correct_reviews += 1;
    }
    review_data.last_reviewed = Some(Utc::now());

    if score < 3 {
        review_data.repetitions = 0;
        review_data.interval = 1;
    } else {
        if review_data.repetitions == 0 {
            review_data.interval = 1;
        } else if review_data.repetitions == 1 {
            review_data.interval = 6;
        } else {
            review_data.interval = (review_data.interval as f64 * review_data.ease_factor).round() as i64;
        }
        review_data.repetitions += 1;
    }

    review_data.ease_factor = calculate_new_ease_factor(review_data.ease_factor, score);

    if review_data.ease_factor < 1.3 {
        review_data.ease_factor = 1.3;
    }

    review_data.next_review = Utc::now() + Duration::days(review_data.interval);
    card.updated_at = Utc::now();
}

fn calculate_new_ease_factor(current_ease: f64, score: u8) -> f64 {
    let score_f64 = score as f64;
    current_ease + (0.1 - (5.0 - score_f64) * (0.08 + (5.0 - score_f64) * 0.02))
}

pub fn get_interval_preview(review_data: &ReviewData, quality: ReviewQuality) -> String {
    let score = quality.to_score();
    let mut temp_data = review_data.clone();

    if score < 3 || temp_data.repetitions == 0 {
        temp_data.interval = 1;
    } else if temp_data.repetitions == 1 {
        temp_data.interval = 6;
    } else {
        temp_data.interval = (temp_data.interval as f64 * temp_data.ease_factor).round() as i64;
    }

    format_interval(temp_data.interval)
}

fn format_interval(days: i64) -> String {
    if days == 0 {
        "<1d".to_string()
    } else if days == 1 {
        "1d".to_string()
    } else if days < 30 {
        format!("{}d", days)
    } else if days < 365 {
        let months = days / 30;
        format!("{}mo", months)
    } else {
        let years = days / 365;
        format!("{}y", years)
    }
}
