use super::{growing_season::GrowingSeason, seasons::Season};
use crate::features::time::Date;

const SEASONS_AHEAD: usize = 1;

pub fn can_add_season(
    season: &Season,
    growing_season: &GrowingSeason,
    saved_seasons: &[Season],
    today: Date,
) -> bool {
    let has_begun = season.starts_on <= today;
    let is_next = *season == growing_season.next_season(saved_seasons, today);
    let mut seasons_ahead = 0;
    for saved in saved_seasons {
        if saved.starts_on > today {
            seasons_ahead += 1;
        }
    }

    has_begun || (is_next && seasons_ahead < SEASONS_AHEAD)
}
