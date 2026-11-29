//! Game save detection. 0x3E0EA4 (manager, request, flag) builds the character
//! save image for the save thread; every save request goes through it
//! (write_character 0x3E11A8 among its seven callers). Completed wishes are
//! removed from the Wishlist file only after it ran (completed.rs), so quitting
//! without saving brings them back with the game's own state.
use core::sync::atomic::{AtomicBool,Ordering};
static SAVED:AtomicBool=AtomicBool::new(false);
/// Forget a save seen before the current unsaved changes.
pub fn forget(){SAVED.store(false,Ordering::Release);}
/// True once after the game saved.
pub fn take()->bool{SAVED.swap(false,Ordering::AcqRel)}
#[cfg(not(test))]
#[forge::hook(offset=0x3e0ea4)]
fn save_image(manager:u32,request:u32,flag:u32)->u32{
 let result=original!(manager,request,flag);
 SAVED.store(true,Ordering::Release);
 result
}
#[cfg(not(test))]
pub fn install(base:u32)->bool{
 if unsafe{crate::native::rd(base+0x3e0ea4)}!=0xe92d4ff0{return false}
 forge::install_hook!(base,save_image);true
}
#[cfg(test)]
pub fn install(_:u32)->bool{true}
