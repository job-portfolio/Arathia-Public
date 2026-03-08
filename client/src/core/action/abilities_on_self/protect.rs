
use crate::battle::battle_feed::Colour;

use crate::FEED;
use crate::USER_FRIENDLY_TARGET_NAME;





pub unsafe fn assign_protect() {
    
    // actor cannot protect themselves
    FEED.add_feed_element( format!("{} cannot protect themselves", USER_FRIENDLY_TARGET_NAME) , Colour::Orange );
}