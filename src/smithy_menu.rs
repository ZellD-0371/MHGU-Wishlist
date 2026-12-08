//! A fifth "Wishlist" button on the hunter smithy's first menu (Weapons / Armor /
//! Upgrade / Decorations), drawn by the game's own button list.
//!
//! Smithy window (menu manager +0x15C, vtable +0x177D988), MHGU 1.4.0:
//! - +0x04 byte: state (1 = first menu, 2 = category list, 5 = decoration list...).
//! - +0x4C byte: the first-menu choice, written on A as page*rows+cursor. The game
//!   acts on 0..3 only; 4 (ours) changes nothing else (0x6F2368).
//! - +0x1F64: list widget (+0xD cursor, +0xE rows, +0x10 page, +0x12 pages,
//!   +0x14 total), set to 4 rows / 4 entries on entering the first menu (0x54EDEC).
//! - +0x2D14: button labels for pane 0: u16 kind (7 = first menu), u16, then 7
//!   slots of (u32 shown, u32 UTF-8 text) from +0x2D18.
pub const STATE_TOP:u8=1;
pub const KIND_TOP:u16=7;
pub const GAME_ENTRIES:u16=4;
pub const OUR_INDEX:u8=4;
/// Widget values with our button added: (rows, pages, total), or None to leave it.
pub fn widened(state:u8,kind:u16,rows:u8,total:u16)->Option<(u8,u16,u16)>{
 (state==STATE_TOP&&kind==KIND_TOP&&rows==GAME_ENTRIES as u8&&total==GAME_ENTRIES).then_some((GAME_ENTRIES as u8+1,1,GAME_ENTRIES+1))
}
/// Our list in the category state (2): first-menu choice stays 4, +0x4D is
/// 0xFF until A writes the chosen index there (0x6F2418; the game does nothing
/// else for choice 4). Up to 7 label slots, so 7 rows a page.
pub const STATE_LIST:u8=2;
pub const ROWS:u8=7;
pub const NONE_CHOSEN:u8=0xff;
/// Weapon banks by the game's weapon category (0x1650022).
pub const WEAPON_BANKS:[u8;14]=[7,14,8,18,9,19,10,16,15,21,20,13,11,17];
/// The game's first-menu choice (0 weapons, 1 armor, 3 decorations) and category
/// for a wished recipe. Armor upgrades belong to the Upgrade menu: not here.
pub fn category_of(kind:u8,level:u8)->Option<(u8,u8)>{
 match kind{
  25=>Some((3,0)),
  1..=5 if level==0=>Some((1,kind-1)),
  7..=21=>WEAPON_BANKS.iter().position(|&b|b==kind).map(|c|(0,c as u8)),
  _=>None,
 }
}
/// Category label message (file 0xE): weapons 2.., armor 0x11.., decorations 0x18.
pub fn category_message(menu:u8,cat:u8)->u16{
 match menu{0=>2+u16::from(cat),1=>0x11+u16::from(cat),_=>0x18}
}
/// Entries shown on `page`: the index range into our list.
pub fn page_range(total:usize,rows:usize,page:usize)->core::ops::Range<usize>{
 let start=(page*rows).min(total);start..(start+rows).min(total)
}
#[cfg(not(test))]
mod native{
 use super::*;
 use core::sync::atomic::{AtomicU32,Ordering};
 use crate::native::{rd,valid};
 use forge::log::prelude::{info,error};
 const WINDOW_VTABLE:u32=0x177d988;
 const MANAGER:u32=0x1899458;
 const MESSAGE_GOT:u32=0x1838bd4;
 const LABELS:[&core::ffi::CStr;9]=[c"Wishlist",c"愿望清单",c"願望清單",c"ウィッシュリスト",c"찜 목록",c"Wunschliste",c"Liste de souhaits",c"Lista desideri",c"Lista de deseos"];
 const DESCS:[&str;9]=[
  "Show the registered equipment\nand produce it here.",
  "显示已登记的装备，\n并在此生产。",
  "顯示已登錄的裝備，\n並在此生產。",
  "登録した装備を表示して\nここで生産します。",
  "찜한 장비를 모아 보고\n바로 생산합니다.",
  "Eingetragene Ausrüstung anzeigen\nund hier herstellen.",
  "Afficher l'équipement enregistré\net le fabriquer ici.",
  "Mostra l'equipaggiamento registrato\ne crealo qui.",
  "Muestra el equipo registrado\ny lo fabrica aquí.",
 ];
 static ADDED:AtomicU32=AtomicU32::new(0);
 static LANG:AtomicU32=AtomicU32::new(0);
 unsafe fn rb(p:u32)->u8{unsafe{core::ptr::read(p as *const u8)}}
 unsafe fn rh(p:u32)->u16{unsafe{core::ptr::read_unaligned(p as *const u16)}}
 unsafe fn wb(p:u32,v:u8){unsafe{core::ptr::write(p as *mut u8,v)}}
 unsafe fn wh(p:u32,v:u16){unsafe{core::ptr::write_unaligned(p as *mut u16,v)}}
 unsafe fn wr(p:u32,v:u32){unsafe{core::ptr::write_unaligned(p as *mut u32,v)}}
 fn window(base:u32)->Option<u32>{
  let manager=unsafe{rd(base+MANAGER)};if !valid(manager){return None}
  let w=unsafe{rd(manager+0x15c)};
  (valid(w)&&unsafe{rd(w)}==base+WINDOW_VTABLE).then_some(w)
 }
 fn text(p:u32)->alloc::string::String{
  if !valid(p){return alloc::string::String::new()}
  let mut v=alloc::vec::Vec::new();for i in 0..64{let b=unsafe{rb(p+i)};if b==0{break}v.push(b);}
  alloc::string::String::from_utf8_lossy(&v).into_owned()
 }
 /// The button block (+0x2D14: u16 kind, u16 style, then 7 slots of shown flag
 /// and text pointer). Going back to the first menu the game only resets the
 /// kind, so we save the first menu's block and put it back ourselves.
 const BLOCK:u32=0x2d14;
 const BLOCK_LEN:usize=4+8*7;
 /// Button icon arrays by kind (pointers to one icon byte per row).
 const ICON_TABLE:u32=0x176f3e4;
 const KIND_WEAPONS:u16=8;
 const KIND_ARMOR:u16=9;
 static mut SAVED:[u8;BLOCK_LEN]=[0;BLOCK_LEN];
 static SAVED_WINDOW:AtomicU32=AtomicU32::new(0);
 /// Where we are: 0 nothing, 1 our groups (weapons / armor / decorations),
 /// 2 the categories of GROUP, 3 inside a production list we entered.
 static LEVEL:AtomicU32=AtomicU32::new(0);
 static GROUP:AtomicU32=AtomicU32::new(0);
 static mut ICONS:[u8;16]=[0;16];
 /// The kind whose icon array points at ICONS (0: none) and its own array.
 static ICON_KIND:AtomicU32=AtomicU32::new(0);
 static ICON_ORIGINAL:AtomicU32=AtomicU32::new(0);
 fn reset(base:u32){
  restore_icons(base);leave_mixed();
  LEVEL.store(0,Ordering::Relaxed);ENTERED.store(u32::MAX,Ordering::Relaxed);SAVED_WINDOW.store(0,Ordering::Relaxed);
 }
 /// Game thread, once a frame. Returns true on the frame our button is chosen
 /// with nothing to show (the caller opens the Wishlist window then).
 /// `enabled`: the smithy button option; off leaves the game's four entries.
 pub fn update(base:u32,enabled:bool)->bool{
  let Some(w)=window(base) else{if LEVEL.load(Ordering::Relaxed)!=0||ICON_KIND.load(Ordering::Relaxed)!=0{reset(base)}return false};
  if !enabled&&LEVEL.load(Ordering::Relaxed)==0{remove_button(w);return false}
  if LEVEL.load(Ordering::Relaxed)!=0&&SAVED_WINDOW.load(Ordering::Relaxed)!=w{reset(base)}
  let widget=w+0x1f64;
  let (state,kind)=unsafe{(rb(w+4),rh(w+BLOCK))};
  if state!=STATE_TOP||kind!=KIND_TOP{return false}
  // B from our lists: the game went back to its first menu.
  match LEVEL.load(Ordering::Relaxed){
   2=>{
    let group=GROUP.load(Ordering::Relaxed) as u8;
    let row=groups().iter().position(|g|g.menu==group).unwrap_or(0);
    show_groups(base,w,row);return false
   }
   0=>{}
   _=>{
    // The cursor came back from +0x4C (our button); clear it so it is not read
    // as a new choice, and put the first menu's labels back.
    // The game put the cursor back from +0x4C with our row count, which can
    // leave it on a second page; set the widened first menu on our button.
    unsafe{
     core::ptr::copy_nonoverlapping(core::ptr::addr_of!(SAVED) as *const u8,(w+BLOCK) as *mut u8,BLOCK_LEN);wb(w+0x4c,0);
     wb(widget+0xe,GAME_ENTRIES as u8+1);wh(widget+0x12,1);wh(widget+0x14,GAME_ENTRIES+1);wh(widget+0x10,0);wb(widget+0xd,OUR_INDEX);
    }
    reset(base);info!("[wishlist-smithy] back to the first menu");return false
   }
  }
  if let Some((rows,pages,total))=widened(state,kind,unsafe{rb(widget+0xe)},unsafe{rh(widget+0x14)}){
   let lang=crate::game_menu::detect(&text(unsafe{rd(w+0x2d1c)}),crate::language::current().map_or(0,|l|l as usize));
   LANG.store(lang as u32,Ordering::Relaxed);
   unsafe{
    wb(widget+0xe,rows);wh(widget+0x12,pages);wh(widget+0x14,total);
    let slot=w+0x2d18+u32::from(OUR_INDEX)*8;
    wr(slot,1);wr(slot+4,LABELS[lang].as_ptr() as u32);
   }
   if ADDED.swap(w,Ordering::Relaxed)!=w{info!("[wishlist-smithy] menu button added (window {:#x}, language {})",w,lang);}
  }
  // A on our button: the game stores 4 and does nothing else.
  if unsafe{rb(w+0x4c)}==OUR_INDEX{
   info!("[wishlist-smithy] menu button chosen");
   if !open_list(base,w){unsafe{wb(w+0x4c,0)};return true}
  }
  false
 }
 /// Option turned off while the first menu shows our button: back to the
 /// game's four entries, the cursor kept on them.
 fn remove_button(w:u32){
  let widget=w+0x1f64;
  let ours=unsafe{rb(w+4)}==STATE_TOP&&unsafe{rh(w+BLOCK)}==KIND_TOP&&unsafe{rb(widget+0xe)}==GAME_ENTRIES as u8+1&&unsafe{rh(widget+0x14)}==GAME_ENTRIES+1;
  if !ours{return}
  unsafe{
   wb(widget+0xe,GAME_ENTRIES as u8);wh(widget+0x14,GAME_ENTRIES);wh(widget+0x12,1);wh(widget+0x10,0);
   if rb(widget+0xd)>=GAME_ENTRIES as u8{wb(widget+0xd,GAME_ENTRIES as u8-1);}
   let slot=w+0x2d18+u32::from(OUR_INDEX)*8;wr(slot,0);wr(slot+4,0);
   if rb(w+0x4c)==OUR_INDEX{wb(w+0x4c,0);}
  }
  ADDED.store(0,Ordering::Relaxed);
  info!("[wishlist-smithy] menu button removed (option off)");
 }
 /// One category of our list: the game's first-menu choice and category, the
 /// label (game text and our count) and the wished recipes in it.
 struct Category{menu:u8,cat:u8,label:alloc::vec::Vec<u8>,recipes:alloc::vec::Vec<crate::model::Recipe>}
 /// One group (a first-menu choice: weapons, armor or decorations).
 struct Group{menu:u8,label:alloc::vec::Vec<u8>}
 static mut CATEGORIES:alloc::vec::Vec<Category>=alloc::vec::Vec::new();
 static mut GROUPS:alloc::vec::Vec<Group>=alloc::vec::Vec::new();
 fn categories()->&'static mut alloc::vec::Vec<Category>{unsafe{&mut *core::ptr::addr_of_mut!(CATEGORIES)}}
 fn groups()->&'static mut alloc::vec::Vec<Group>{unsafe{&mut *core::ptr::addr_of_mut!(GROUPS)}}
 /// Indices into CATEGORIES of one group, in the game's order.
 fn categories_of(menu:u8)->alloc::vec::Vec<usize>{categories().iter().enumerate().filter(|(_,c)|c.menu==menu).map(|(i,_)|i).collect()}
 /// The category we entered (index into CATEGORIES), u32::MAX when none.
 static ENTERED:AtomicU32=AtomicU32::new(u32::MAX);
 /// The game's category text (message file 0xE, the same call 0x6F29C8 makes).
 fn game_text(base:u32,id:u16)->alloc::vec::Vec<u8>{
  let holder=unsafe{rd(base+MESSAGE_GOT)};if !valid(holder){return alloc::vec::Vec::new()}
  let manager=unsafe{rd(holder)};if !valid(manager){return alloc::vec::Vec::new()}
  let get:extern "C" fn(u32,u32,u32)->u32=unsafe{core::mem::transmute(base+0x55bc7c)};
  text(get(manager,0xe,u32::from(id))).into_bytes()
 }
 fn wished()->alloc::vec::Vec<crate::model::Recipe>{
  crate::STATE.with(|s|s.list.slots.iter().flatten().map(|e|e.recipe).collect())
 }
 fn with_count(mut label:alloc::vec::Vec<u8>,count:usize)->alloc::vec::Vec<u8>{
  label.extend_from_slice(alloc::format!(" ({})",count).as_bytes());label.push(0);label
 }
 /// Build our groups and categories from the wishlist and show the groups.
 fn open_list(base:u32,w:u32)->bool{
  // Save the first menu's buttons; group names are its own texts.
  unsafe{core::ptr::copy_nonoverlapping((w+BLOCK) as *const u8,core::ptr::addr_of_mut!(SAVED) as *mut u8,BLOCK_LEN);}
  if !collect(base){return false}
  SAVED_WINDOW.store(w,Ordering::Relaxed);
  show_groups(base,w,0);decide_sound(base);
  true
 }
 /// Categories and groups from the wishlist; false when nothing is wished here.
 fn collect(base:u32)->bool{
  let list=categories();list.clear();
  for recipe in wished(){
   let Some((menu,cat))=category_of(recipe.kind,recipe.level) else{continue};
   match list.iter_mut().find(|c|c.menu==menu&&c.cat==cat){
    Some(c)=>c.recipes.push(recipe),
    None=>list.push(Category{menu,cat,label:alloc::vec::Vec::new(),recipes:alloc::vec![recipe]}),
   }
  }
  list.sort_by_key(|c|(c.menu,c.cat));
  for c in list.iter_mut(){c.label=with_count(game_text(base,category_message(c.menu,c.cat)),c.recipes.len());}
  info!("[wishlist-smithy] categories: {}",list.len());
  let g=groups();g.clear();
  if list.is_empty(){return false}
  for c in list.iter(){
   if g.iter().any(|x|x.menu==c.menu){continue}
   let count:usize=list.iter().filter(|x|x.menu==c.menu).map(|x|x.recipes.len()).sum();
   // The saved first menu holds the game's own group names.
   let name=text(unsafe{rd(core::ptr::addr_of!(SAVED) as u32+0x2d1c-BLOCK+u32::from(c.menu)*8)});
   g.push(Group{menu:c.menu,label:with_count(name.into_bytes(),count)});
  }
  true
 }
 /// Our list in the game's category state: `count` rows, cursor on `row`.
 /// The game's decide sound (what its own A plays going down a menu).
 fn decide_sound(base:u32){
  let play:extern "C" fn(u32,u32)=unsafe{core::mem::transmute(base+0x54f260)};play(0,6);
 }
 /// Style +0x2D16: 1 draws the category icons (0x6F29C8 writes 1 for weapons
 /// and armor, 0 for decorations; the first menu keeps its own).
 fn show(w:u32,count:usize,row:usize,kind:u16,style:Option<u16>,level:u32){
  let base=forge::mem::text_addr();let widget=w+0x1f64;
  type Init=extern "C" fn(u32,u32,u32,u32);type Total=extern "C" fn(u32,u32,u32);
  let init:Init=unsafe{core::mem::transmute(base+0x54edec)};let total:Total=unsafe{core::mem::transmute(base+0x54ee34)};
  let rows=(count as u32).clamp(1,u32::from(ROWS));
  unsafe{wb(widget+0xd,0);}
  init(widget,rows,1,0);total(widget,count as u32,3);
  let row=row.min(count.saturating_sub(1)) as u32;
  unsafe{wh(widget+0x10,(row/rows) as u16);wb(widget+0xd,(row%rows) as u8);}
  unsafe{wh(w+BLOCK,kind);if let Some(style)=style{wh(w+BLOCK+2,style);}wb(w+0x4c,OUR_INDEX);wb(w+0x4d,NONE_CHOSEN);wb(w+4,STATE_LIST);}
  LEVEL.store(level,Ordering::Relaxed);
  fill_labels(w);
 }
 fn show_groups(base:u32,w:u32,row:usize){
  restore_icons(base);
  let style=unsafe{u16::from_le_bytes([SAVED[2],SAVED[3]])};
  show(w,groups().len(),row,KIND_TOP,Some(style),1);
 }
 fn show_categories(base:u32,w:u32,menu:u8,row:usize){
  let kind=if menu==0{KIND_WEAPONS}else{KIND_ARMOR};
  let cats:alloc::vec::Vec<u8>=categories_of(menu).iter().map(|&i|categories()[i].cat).collect();
  set_icons(base,kind,&cats);
  GROUP.store(u32::from(menu),Ordering::Relaxed);
  show(w,cats.len(),row,kind,Some(1),2);
 }
 /// Point the icon array of `kind` at ours: the game's icon of each category.
 fn set_icons(base:u32,kind:u16,cats:&[u8]){
  restore_icons(base);
  let entry=base+ICON_TABLE+u32::from(kind)*4;
  let original=unsafe{rd(entry)};if !valid(original){return}
  let icons=unsafe{&mut *core::ptr::addr_of_mut!(ICONS)};
  for (i,slot) in icons.iter_mut().enumerate(){*slot=cats.get(i).map_or(0,|&c|unsafe{rb(original+u32::from(c))});}
  ICON_ORIGINAL.store(original,Ordering::Relaxed);ICON_KIND.store(u32::from(kind),Ordering::Relaxed);
  unsafe{wr(entry,icons.as_ptr() as u32);}
 }
 fn restore_icons(base:u32){
  let kind=ICON_KIND.swap(0,Ordering::Relaxed);
  if kind!=0{unsafe{wr(base+ICON_TABLE+kind*4,ICON_ORIGINAL.load(Ordering::Relaxed));}}
 }
 /// Label pointers of the rows we show now.
 fn labels()->alloc::vec::Vec<u32>{
  match LEVEL.load(Ordering::Relaxed){
   1=>groups().iter().map(|g|g.label.as_ptr() as u32).collect(),
   2=>categories_of(GROUP.load(Ordering::Relaxed) as u8).iter().map(|&i|categories()[i].label.as_ptr() as u32).collect(),
   _=>alloc::vec::Vec::new(),
  }
 }
 fn fill_labels(w:u32){
  let labels=labels();let widget=w+0x1f64;
  let (rows,page)=(unsafe{rb(widget+0xe)} as usize,unsafe{rh(widget+0x10)} as usize);
  let range=page_range(labels.len(),rows.max(1),page);
  for slot in 0..usize::from(ROWS){
   let p=w+0x2d18+slot as u32*8;
   match labels.get(range.start+slot).filter(|_|range.start+slot<range.end){
    Some(&label)=>unsafe{wr(p,1);wr(p+4,label);},
    None=>unsafe{wr(p,0);},
   }
  }
 }
 /// Game thread, once a frame: keep our labels, go down a level on A the way
 /// the game's own A does, and come back to our list when the game returns to
 /// its category state from a production list we entered.
 pub fn update_list(base:u32){
  let Some(w)=window(base) else{if MIXED.load(Ordering::Relaxed){leave_mixed();}return};
  let level=LEVEL.load(Ordering::Relaxed);
  if level==4{update_mixed(base,w);return}
  if level==0||unsafe{rb(w+4)}!=STATE_LIST{return}
  if unsafe{rb(w+0x4c)}!=OUR_INDEX{
   // Back from a production list: the game rebuilt its own categories.
   if level!=3{return}
   let Some(c)=categories().get(ENTERED.swap(u32::MAX,Ordering::Relaxed) as usize) else{reset(base);return};
   let menu=c.menu;info!("[wishlist-smithy] back to our list (menu {})",menu);
   if categories_of(menu).len()==1{
    let row=groups().iter().position(|g|g.menu==menu).unwrap_or(0);show_groups(base,w,row);
   }else{
    let row=categories_of(menu).iter().position(|&i|categories()[i].cat==c.cat).unwrap_or(0);show_categories(base,w,menu,row);
   }
   return
  }
  fill_labels(w);
  let chosen=unsafe{rb(w+0x4d)};if chosen==NONE_CHOSEN{return}
  let chosen=usize::from(chosen);
  if level==1{
   let Some(menu)=groups().get(chosen).map(|g|g.menu) else{unsafe{wb(w+0x4d,NONE_CHOSEN)};return};
   info!("[wishlist-smithy] group {} chosen",menu);
   // A group with one category (decorations always) goes straight to its list.
   let cats=categories_of(menu);
   // Weapons and armor: one list of every wished entry of the group.
   if menu!=3{enter_mixed(base,w,menu);}
   else if cats.len()==1{enter(base,w,cats[0]);}
   else{show_categories(base,w,menu,0);decide_sound(base);}
   return
  }
  let Some(&i)=categories_of(GROUP.load(Ordering::Relaxed) as u8).get(chosen) else{unsafe{wb(w+0x4d,NONE_CHOSEN)};return};
  enter(base,w,i);
 }
 /// Open the production list of category `i` the way the game's own A does.
 fn enter(base:u32,w:u32,i:usize){
  let Some(c)=categories().get(i) else{return};
  info!("[wishlist-smithy] enter category {} (menu {}, category {}, {} wished)",i,c.menu,c.cat,c.recipes.len());
  restore_icons(base);
  ENTERED.store(i as u32,Ordering::Relaxed);LEVEL.store(3,Ordering::Relaxed);
  unsafe{wb(w+0x4c,c.menu);wb(w+0x4d,c.cat);wr(w+0x1f6c,0);}
  let after:extern "C" fn(u32,u32)=unsafe{core::mem::transmute(base+0x54f260)};
  if c.menu==3{
   // 0x6F2850: decoration list.
   let build:extern "C" fn(u32)->u32=unsafe{core::mem::transmute(base+0x6f2db0)};
   unsafe{wb(w+4,4);wh(w+0x62,0);wh(w+0x68,0);}
   build(w);
  }else{
   // 0x6F2460: weapon / armor list.
   let open:extern "C" fn(u32)=unsafe{core::mem::transmute(base+0x6f2c90)};
   unsafe{wb(w+4,3);}
   open(w);
  }
  after(0,6);
 }
 /// Our mixed weapon / armor list runs in a window state the game does not
 /// have (it skips its per-state code for states above 8), with the game's own
 /// list handler 0x6F31D8 called from here. Entries hold an index into TABLE
 /// (real bank and record index); the record lookup 0x6F9658 maps it back and
 /// points +0x5C at that entry's bank, so rows, details and production each
 /// see their own equipment type.
 const OUR_STATE:u8=0x5a;
 static MIXED:core::sync::atomic::AtomicBool=core::sync::atomic::AtomicBool::new(false);
 static BUILDING:core::sync::atomic::AtomicBool=core::sync::atomic::AtomicBool::new(false);
 static MIXED_MENU:AtomicU32=AtomicU32::new(0);
 static MIXED_WINDOW:AtomicU32=AtomicU32::new(0);
 static mut TABLE:alloc::vec::Vec<(u16,u16)>=alloc::vec::Vec::new();
 fn table()->&'static mut alloc::vec::Vec<(u16,u16)>{unsafe{&mut *core::ptr::addr_of_mut!(TABLE)}}
 fn leave_mixed(){MIXED.store(false,Ordering::Relaxed);table().clear();locked().clear();}
 /// Open the mixed list of a group (0 weapons, 1 armor).
 fn enter_mixed(base:u32,w:u32,menu:u8){
  let cats=categories_of(menu);let Some(&first)=cats.first() else{return};
  let cat=categories()[first].cat;
  restore_icons(base);
  ENTERED.store(u32::MAX,Ordering::Relaxed);
  MIXED_MENU.store(u32::from(menu),Ordering::Relaxed);MIXED_WINDOW.store(w,Ordering::Relaxed);MIXED.store(true,Ordering::Relaxed);
  LEVEL.store(4,Ordering::Relaxed);
  unsafe{wb(w+0x4c,menu);wb(w+0x4d,cat);wr(w+0x1f6c,0);}
  // 0x6F2460: the game's own entry (state 3, then 0x6F2C90 builds the list).
  let open:extern "C" fn(u32)=unsafe{core::mem::transmute(base+0x6f2c90)};
  unsafe{wb(w+4,3);}
  open(w);
  unsafe{wb(w+4,OUR_STATE);}
  aim_bank(w);
  info!("[wishlist-smithy] mixed list opened (menu {}, {} rows)",menu,unsafe{rh(w+0x62)});
  decide_sound(base);
 }
 /// Point +0x5C at the bank of the entry under the cursor.
 fn aim_bank(w:u32){
  let (cursor,rows,page)=unsafe{(u32::from(rb(w+0x1f71)),u32::from(rb(w+0x1f72)),u32::from(rh(w+0x1f74)))};
  let entry=page*rows.max(1)+cursor;
  if entry>=u32::from(unsafe{rh(w+0x62)}){return}
  let index=unsafe{rh(w+0xcc+entry*6)};
  if let Some(&(bank,_))=table().get(usize::from(index)){unsafe{wh(w+0x5c,bank);}}
 }
 /// What the game's state 3 does when its list returns 2 (0x6F1E30), without
 /// the sound: the list panes close and the category panes come back.
 fn close_list(base:u32,w:u32){
  leave_mixed();
  unsafe{
   wb(w+4,STATE_LIST);
   let task=rd(w+0x3210);
   if task!=0{wb(w+0x3b,0);let f:extern "C" fn(u32)=core::mem::transmute(base+0x4af894);f(task);}
   let f:extern "C" fn(u32)=core::mem::transmute(base+0x6f4dc4);f(w);
   let hide:extern "C" fn(u32,u32)=core::mem::transmute(base+0x65cbc4);hide(w,8);hide(w,9);
   let rebuild:extern "C" fn(u32,u32)=core::mem::transmute(base+0x6f29c8);rebuild(w,u32::from(rb(w+0x4d)));
   let help:extern "C" fn(u32,u32,u32,u32,u32,u32)=core::mem::transmute(base+0x65e5bc);
   help(4,1,0xe,if rb(w+0x4c)==1{0x4a}else{0x3e},0,0);
   let f:extern "C" fn(u32,u32)=core::mem::transmute(base+0x65e794);f(2,0x21);
  }
 }
 /// Equipment box (box manager at [0x1856FE8]): slot s is at +0x1C + s*0x2C,
 /// +4 packed (type bits 0-4, level - 1 bits 5-9), +6 equipment ID; 0x1418E0
 /// gives the slot count. The owned weapon a level-up wish starts from.
 fn owned_slot(base:u32,x:&crate::model::Recipe)->Option<u32>{
  let manager=unsafe{rd(base+0x1856fe8)};if !valid(manager){return None}
  let count:extern "C" fn(u32,u32)->u32=unsafe{core::mem::transmute(base+0x1418e0)};
  let n=count(manager,0).min(2000);
  let level=u16::from(core::hint::black_box(x.level));
  let at=|s:u32|{let p=manager+0x1c+s*0x2c;unsafe{(rh(p+4),rh(p+6))}};
  if level<2{
   // Level 1: the upgrade from the parent weapon, which must have reached
   // the tree's level (weapon-tree.csv).
   let &(_,_,parent,need)=crate::weapon_tree_generated::WEAPON_TREE.iter().find(|t|t.0==x.kind&&t.1==x.id)?;
   return (0..n).find(|&s|{let (packed,id)=at(s);id==parent&&u16::from(x.kind)==packed&31&&((packed>>5)&31)+1>=u16::from(need)})
  }
  // A later level: the same weapon one level below.
  (0..n).find(|&s|{let (packed,id)=at(s);id==x.id&&u16::from(x.kind)==packed&31&&(packed>>5)&31==level-2})
 }
 /// The level-up wish of a list entry (our table index), if it is one.
 fn fake_of_entry(i:usize)->Option<crate::model::Recipe>{
  let &(_,index)=table().get(i)?;
  if index&FAKE_FLAG==0{return None}
  fake_recipes().get(usize::from(index&!FAKE_FLAG)).copied()
 }
 /// Row fill (0x6F53E4: 8 rows of 0x30 bytes from +0x28D4 for entries
 /// page*8..): level-up rows get the level-up flag (+0x28E0 bit 0, read by
 /// the level-up commit 0x70301C) and the level-up price (+0x28E4; the list
 /// shows twice the weapon's price, the Upgrade menu the price itself).
 #[forge::hook(offset=0x6f53e4)]
 fn row_fill(w:u32,page:u32,flag:u32)->u32{
  let r=original!(w,page,flag);
  if MIXED.load(Ordering::Relaxed)&&!BUILDING.load(Ordering::Relaxed)&&w==MIXED_WINDOW.load(Ordering::Relaxed){
   let count=u32::from(unsafe{rh(w+0x62)});
   for i in 0..8u32{
    let e=page*8+i;if e>=count{break}
    let Some(x)=fake_of_entry(usize::from(unsafe{rh(w+0xcc+e*6)})) else{continue};
    let row=w+0x28d4+i*0x30;
    // Bit 0 raises the level, bit 1 turns the parent into this weapon.
    let flag=if core::hint::black_box(x.level)<2{2}else{1};
    unsafe{wh(row+0xc,flag);wr(row+0x10,rd(row+0x10)/2);}
   }
  }
  r
 }
 /// Category material selection display (0x6F8E48) draws the production
 /// list's layout only in window state 3 (7 for the Upgrade menu); our list
 /// runs in its own state, so it sees 3 for the call.
 #[forge::hook(offset=0x6f8e48)]
 fn selection_display(w:u32)->u32{
  if !(MIXED.load(Ordering::Relaxed)&&w==MIXED_WINDOW.load(Ordering::Relaxed)&&unsafe{rb(w+4)}==OUR_STATE){return original!(w)}
  unsafe{wb(w+4,3);}
  let r=original!(w);
  if unsafe{rb(w+4)}==3{unsafe{wb(w+4,OUR_STATE);}}
  r
 }
 /// Called by the production hook (0x6FB224) before it makes a new weapon:
 /// on a level-up row of our list, the owned weapon is levelled up instead by
 /// the Upgrade menu's commit 0x70301C, which reads the box slot from the box
 /// grid (+0x20BC column, +0x20BD row, +0x20BE columns, +0x20BF rows, +0x20C0
 /// page) and the row from +0x1F71, then pays through 0x6FBCFC. True if done.
 pub fn level_up_commit(w:u32)->bool{
  if !(MIXED.load(Ordering::Relaxed)&&w==MIXED_WINDOW.load(Ordering::Relaxed)){return false}
  let base=forge::mem::text_addr();
  let Some(x)=cursor_entry(w).and_then(fake_of_entry) else{return false};
  let Some(slot)=owned_slot(base,&x) else{info!("[wishlist-smithy] level-up: weapon no longer owned");return false};
  let grid=w+0x20bc;let mut saved=[0u8;6];
  for (k,b) in saved.iter_mut().enumerate(){*b=unsafe{rb(grid+k as u32)};}
  unsafe{
   wb(grid,(slot%10) as u8);wb(grid+1,((slot/10)%10) as u8);wb(grid+2,10);wb(grid+3,10);wh(grid+4,(slot/100) as u16);
   // The commit takes the row from the list cursor, the payment from +0x44.
   let row=rb(w+0x44);let cursor=rb(w+0x1f71);wb(w+0x1f71,row);
   let commit:extern "C" fn(u32)=core::mem::transmute(base+0x70301c);commit(w);
   wb(w+0x1f71,cursor);
   // "Equip it now?" equips the box slot in +0x66 (0x6FB224 sets it for new gear).
   wh(w+0x66,slot as u16);
  }
  for (k,b) in saved.iter().enumerate(){unsafe{wb(grid+k as u32,*b);}}
  info!("[wishlist-smithy] level-up: box slot {} (id {} to level {})",slot,x.id,x.level);
  true
 }
 /// True when the wishlist no longer matches the categories we built.
 fn wishes_changed()->bool{
  let mut now:alloc::vec::Vec<crate::model::Recipe>=wished().into_iter().filter(|r|category_of(r.kind,r.level).is_some()).collect();
  let mut had:alloc::vec::Vec<crate::model::Recipe>=categories().iter().flat_map(|c|c.recipes.iter().copied()).collect();
  if now.len()!=had.len(){return true}
  let key=|r:&crate::model::Recipe|(r.kind,r.id,r.level,r.group,r.points);
  now.sort_by_key(key);had.sort_by_key(key);
  now!=had
 }
 /// Game thread, once a frame while our mixed list is open.
 fn update_mixed(base:u32,w:u32){
  let state=unsafe{rb(w+4)};
  if state!=OUR_STATE{
   info!("[wishlist-smithy] mixed list left (state {})",state);
   leave_mixed();LEVEL.store(0,Ordering::Relaxed);return
  }
  aim_bank(w);
  // A wish completed here (or changed elsewhere): rebuild and reopen the list.
  if unsafe{rb(w+5)}==0&&wishes_changed(){
   let menu=MIXED_MENU.load(Ordering::Relaxed) as u8;
   collect(base);
   info!("[wishlist-smithy] wishlist changed: list rebuilt");
   if categories_of(menu).is_empty(){
    // Nothing left in this group: what B does.
    close_list(base,w);
    let row=groups().iter().position(|g|g.menu==menu).unwrap_or(0);
    show_groups(base,w,row);return
   }
   unsafe{wb(w+4,3);}
   let open:extern "C" fn(u32)=unsafe{core::mem::transmute(base+0x6f2c90)};open(w);
   unsafe{wb(w+4,OUR_STATE);}
   aim_bank(w);return
  }
  // A on a row the game would not list: nothing (no forging from nothing).
  // Only while the list itself is browsed (sub-state 0, 0x6F3274); its dialogs
  // (equip now?, category materials) take A on their own.
  if unsafe{rb(w+5)}==0&&cursor_entry(w).is_some_and(|i|locked().get(i).copied().unwrap_or(false))&&unsafe{rd(w+0x6c)}&0x2000!=0{
   unsafe{wr(w+0x6c,rd(w+0x6c)&!0x2000);}
   // A level-up wish whose weapon is owned: the game's own list takes A (its
   // material and money check, its dialog); `level_up_commit` levels it up.
   if cursor_entry(w).and_then(fake_of_entry).is_some_and(|x|owned_slot(base,&x).is_some()){
    unsafe{wr(w+0x6c,rd(w+0x6c)|0x2000);}
   }else{
    // The game's own refusal sound for a row that cannot be forged (0x6F4628).
    let sound:extern "C" fn(u32,u32)=unsafe{core::mem::transmute(base+0x54f260)};sound(0,3);
    info!("[wishlist-smithy] A ignored on a row not available yet");
   }
  }
  let handle:extern "C" fn(u32)->u32=unsafe{core::mem::transmute(base+0x6f31d8)};
  let r=handle(w);
  // The window update refreshes these each frame; clear them so a frame it
  // skips does not hand the same press to the list twice.
  unsafe{wr(w+0x6c,0);wr(w+0x70,0);wr(w+0x74,0);}
  if r==2{
   // B: what the game's state 3 does on 2 (0x6F1E30), then our groups.
   info!("[wishlist-smithy] mixed list closed with B");
   close_list(base,w);
   unsafe{let sound:extern "C" fn(u32,u32)=core::mem::transmute(base+0x54f260);sound(0,2);}
   let menu=MIXED_MENU.load(Ordering::Relaxed) as u8;
   let row=groups().iter().position(|g|g.menu==menu).unwrap_or(0);
   show_groups(base,w,row);
   return
  }
  if unsafe{rb(w+4)}!=OUR_STATE{info!("[wishlist-smithy] list handler set state {} (returned {})",unsafe{rb(w+4)},r);}
  aim_bank(w);
 }
 /// The wished recipe a record row is, if any: same equipment and the same
 /// materials (which tells a forge row from an upgrade row of one weapon).
 fn matching(rec:u32,sub:u8,bank:u16,recipes:&[crate::model::Recipe])->Option<usize>{
  let vt=unsafe{rd(rec)};
  let get:extern "C" fn(u32,u32)->u32=unsafe{core::mem::transmute(rd(vt+0x18))};
  let id=get(rec,u32::from(sub));
  let item:extern "C" fn(u32,u32)->u32=unsafe{core::mem::transmute(rd(vt+0x20))};
  let count:extern "C" fn(u32,u32)->u32=unsafe{core::mem::transmute(rd(vt+0x24))};
  let raw=crate::model::Recipe{kind:bank as u8,id:id as u16,materials:core::array::from_fn(|i|crate::model::Material{id:item(rec,i as u32) as u16,count:count(rec,i as u32)&0xff}),..Default::default()};
  let mut have=raw.totals();have.sort_by_key(|m|m.id);
  recipes.iter().position(|x|{
   if u16::from(x.kind)!=bank||u32::from(x.id)!=id{return false}
   let mut want=x.totals();want.sort_by_key(|m|m.id);
   want.len()==have.len()&&want.iter().zip(have.iter()).all(|(a,b)|a.id==b.id&&a.count==b.count)
  })
 }
 /// The mixed list: every wished entry of the group's banks, built bank by bank
 /// with the game's builder. Wished rows the game leaves out (not available
 /// yet, like an upgrade of a weapon not owned) are added from the records and
 /// marked so A does nothing on them.
 fn build_mixed(w:u32,original_build:&dyn Fn(u32)->u32)->u32{
  let base=forge::mem::text_addr();
  let menu=MIXED_MENU.load(Ordering::Relaxed) as u8;
  let mut recipes:alloc::vec::Vec<crate::model::Recipe>=alloc::vec::Vec::new();
  for i in categories_of(menu){recipes.extend_from_slice(&categories()[i].recipes);}
  let mut banks:alloc::vec::Vec<u16>=recipes.iter().map(|x|u16::from(x.kind)).collect();banks.sort_unstable();banks.dedup();
  let record:extern "C" fn(u32,u32,u32)->u32=unsafe{core::mem::transmute(base+0x6f9658)};
  let mut entries:alloc::vec::Vec<[u8;6]>=alloc::vec::Vec::new();
  let t=table();t.clear();let locked=locked();locked.clear();set_fakes_used(0);
  let mut found=alloc::vec![false;recipes.len()];
  BUILDING.store(true,Ordering::Relaxed);
  let mut r=0;
  for &bank in &banks{
   unsafe{wh(w+0x5c,bank);}
   r=original_build(w);
   let mut listed:alloc::vec::Vec<(u16,u8)>=alloc::vec::Vec::new();
   for i in 0..u32::from(unsafe{rh(w+0x62)}){
    let e=w+0xcc+i*6;
    let (index,sub)=(unsafe{rh(e)},unsafe{rb(e+2)});
    listed.push((index,sub));
    let rec=record(w,u32::from(bank),u32::from(index));if !valid(rec){continue}
    let Some(k)=matching(rec,sub,bank,&recipes) else{continue};
    found[k]=true;
    let mut bytes=[0u8;6];for (n,b) in bytes.iter_mut().enumerate(){*b=unsafe{rb(e+n as u32)};}
    t.push((bank,index));entries.push(bytes);locked.push(false);
   }
   // Wished rows of this bank the game did not list.
   if recipes.iter().enumerate().any(|(k,x)|!found[k]&&u16::from(x.kind)==bank){
    let weapon=(7..=21).contains(&bank);
    let subs:u8=if bank<6{4}else{1};
    let mut misses=0;
    for index in 0..0x400u16{
     let rec=record(w,u32::from(bank),u32::from(index));
     // Skip holes in the record bank; stop only after a long run of them.
     if !valid(rec){misses+=1;if misses>64{break}continue}
     misses=0;
     for sub in 0..subs{
      if listed.contains(&(index,sub)){continue}
      // Weapon records are one per level: the wished level names the record
      // (an upgrade's points-paid materials are not on the record's list).
      let k=if weapon{
       let vt=unsafe{rd(rec)};
       let get:extern "C" fn(u32,u32)->u32=unsafe{core::mem::transmute(rd(vt+0x18))};
       let (id,level)=(get(rec,u32::from(sub)),unsafe{rh(rec+4)});
       recipes.iter().enumerate().position(|(k,x)|!found[k]&&u16::from(x.kind)==bank&&u32::from(x.id)==id&&u16::from(x.level.max(1))==level)
      }else{matching(rec,sub,bank,&recipes)};
      let Some(k)=k else{continue};
      if found[k]{continue}
      found[k]=true;
      let level=if weapon{unsafe{rh(rec+4)}.wrapping_sub(1)}else{0};
      let [a,b]=index.to_le_bytes();let [c,d]=level.to_le_bytes();
      t.push((bank,index));entries.push([a,b,sub,0xff,c,d]);locked.push(true);
     }
    }
    // Weapon level-ups (weaponProcess) have no record in the smithy's forge
    // table (weaponCreate). Give them a record of the forge table's class,
    // filled from the wish, so the game's rows and details can show them.
    for (k,x) in recipes.iter().enumerate(){
     if found[k]||u16::from(x.kind)!=bank{continue}
     if !weapon||fakes_used()>=FAKE_MAX{info!("[wishlist-smithy] wished not found: bank {} id {} level {}",bank,x.id,x.level);continue}
     let f=fakes_used();set_fakes_used(f+1);
     let rec=fake_record(base,f,x);
     found[k]=true;
     // black_box keeps LLVM from turning this into uqsub8, which Recomp lacks.
     let lv=u16::from(core::hint::black_box(x.level));let level=if lv>1{lv-1}else{0};
     let [c,d]=level.to_le_bytes();
     t.push((bank,FAKE_FLAG|f as u16));entries.push([0,0,0,0xff,c,d]);locked.push(true);
     info!("[wishlist-smithy] level-up row made: bank {} id {} level {} (record {:#x})",bank,x.id,x.level,rec);
    }
   }
  }
  BUILDING.store(false,Ordering::Relaxed);
  for (i,bytes) in entries.iter().enumerate(){
   let e=w+0xcc+i as u32*6;
   for (k,&b) in bytes.iter().enumerate(){unsafe{wb(e+k as u32,b);}}
   unsafe{wh(e,i as u16);}
  }
  unsafe{wh(w+0x62,entries.len() as u16);}
  if let Some(&(bank,_))=t.first(){unsafe{wh(w+0x5c,bank);}}
  let missing=found.iter().filter(|f|!**f).count();
  info!("[wishlist-smithy] mixed list built: {} rows ({} not available) from {} banks, {} wished not found",entries.len(),locked.iter().filter(|l|**l).count(),banks.len(),missing);
  r
 }
 static mut LOCKED:alloc::vec::Vec<bool>=alloc::vec::Vec::new();
 /// Records we make for weapon level-ups: the 0x2C-byte weaponCreate record
 /// (vtable 0x1768234; +4 level, +6 weapon ID, +0xA 4 x u16 item, +0x12 4 x
 /// u8 count, +0x1A provision group, +0x1C provision value, +0x1E scraps).
 const FAKE_MAX:usize=32;
 const FAKE_FLAG:u16=0x8000;
 #[repr(C,align(4))]
 struct Fakes([[u8;0x2c];FAKE_MAX]);
 static mut FAKES:Fakes=Fakes([[0;0x2c];FAKE_MAX]);
 static FAKES_USED:AtomicU32=AtomicU32::new(0);
 static mut FAKE_RECIPES:alloc::vec::Vec<crate::model::Recipe>=alloc::vec::Vec::new();
 fn fake_recipes()->&'static mut alloc::vec::Vec<crate::model::Recipe>{unsafe{&mut *core::ptr::addr_of_mut!(FAKE_RECIPES)}}
 fn fakes_used()->usize{FAKES_USED.load(Ordering::Relaxed) as usize}
 fn set_fakes_used(n:usize){FAKES_USED.store(n as u32,Ordering::Relaxed);if n==0{fake_recipes().clear();}}
 fn fake_address(f:usize)->u32{unsafe{core::ptr::addr_of!(FAKES.0[f]) as u32}}
 fn fake_record(base:u32,f:usize,x:&crate::model::Recipe)->u32{
  let a=fake_address(f);
  fake_recipes().push(*x);
  unsafe{
   for k in 0..0x2c{wb(a+k,0);}
   wr(a,base+0x1768234);
   wh(a+4,u16::from(x.level.max(1)));wh(a+6,x.id);
   for (i,m) in x.materials.iter().enumerate(){
    if m.id==0||m.count==0{continue}
    wh(a+0xa+i as u32*2,m.id);wb(a+0x12+i as u32,(m.count&0xff) as u8);
   }
   wh(a+0x1a,x.group);wh(a+0x1c,x.points);
  }
  a
 }
 fn locked()->&'static mut alloc::vec::Vec<bool>{unsafe{&mut *core::ptr::addr_of_mut!(LOCKED)}}
 /// The list entry under the cursor.
 fn cursor_entry(w:u32)->Option<usize>{
  let (cursor,rows,page)=unsafe{(u32::from(rb(w+0x1f71)),u32::from(rb(w+0x1f72)),u32::from(rh(w+0x1f74)))};
  let entry=page*rows.max(1)+cursor;
  (entry<u32::from(unsafe{rh(w+0x62)})).then(||usize::from(unsafe{rh(w+0xcc+entry*6)}))
 }
 /// Row display data (0x6F8648 reads +0x5C once per row while it fills
 /// +0x2D60 + row*0x18): run it once per bank on the page and keep each row's
 /// block from the run with its own bank; the cursor's bank runs last.
 #[forge::hook(offset=0x6f8648)]
 fn row_display(w:u32){
  if !(MIXED.load(Ordering::Relaxed)&&!BUILDING.load(Ordering::Relaxed)&&w==MIXED_WINDOW.load(Ordering::Relaxed)){original!(w);return}
  let (rows,page)=unsafe{(u32::from(rb(w+0x1f72)).max(1),u32::from(rh(w+0x1f74)))};
  let count=u32::from(unsafe{rh(w+0x62)});
  let mut banks=[0u16;8];
  for (i,b) in banks.iter_mut().enumerate(){
   let e=page*rows+i as u32;if i as u32>=rows||e>=count{continue}
   if let Some(&(bank,_))=table().get(usize::from(unsafe{rh(w+0xcc+e*6)})){*b=bank;}
  }
  aim_bank(w);let cursor_bank=unsafe{rh(w+0x5c)};
  let mut saved=[[0u8;0x18];8];let mut keep=[false;8];
  for i in 0..8{
   let bank=banks[i];if bank==0||bank==cursor_bank||keep[i]{continue}
   unsafe{wh(w+0x5c,bank);}
   original!(w);
   for j in 0..8{if banks[j]==bank{keep[j]=true;let p=w+0x2d60+j as u32*0x18;for k in 0..0x18{saved[j][k]=unsafe{rb(p+k as u32)};}}}
  }
  unsafe{wh(w+0x5c,cursor_bank);}
  original!(w);
  for j in 0..8{if keep[j]{let p=w+0x2d60+j as u32*0x18;for k in 0..0x18{unsafe{wb(p+k as u32,saved[j][k]);}}}}
 }
 /// True while our wishlist lists (mixed, or a list we entered) are open: the
 /// rows are all wished, so no wish pins there.
 pub fn own_list()->bool{matches!(LEVEL.load(Ordering::Relaxed),3|4)}
 /// After the list pane's update (0x58B908): our title over the category name
 /// (text group 5, object 1, the one 0x56FC58 sets from +0x2D5D).
 pub fn retitle(pane:u32){
  if !own_list(){return}
  let base=forge::mem::text_addr();
  let Some(w)=window(base) else{return};
  if !valid(pane)||unsafe{rd(pane+0x50)}!=w+0x2d50{return}
  let panes=unsafe{rd(w+0x34)};if !valid(panes)||unsafe{rd(panes+2*4)}!=pane{return}
  let set:extern "C" fn(u32,u32,u32,u32)->u32=unsafe{core::mem::transmute(base+0x56ea08)};
  set(pane,5,1,LABELS[(LANG.load(Ordering::Relaxed) as usize).min(8)].as_ptr() as u32);
 }
 // Record lookup (window, bank, index): our indices in the mixed list.
 #[forge::hook(offset=0x6f9658)]
 fn record_lookup(w:u32,bank:u32,index:u32)->u32{
  if MIXED.load(Ordering::Relaxed)&&!BUILDING.load(Ordering::Relaxed)&&w==MIXED_WINDOW.load(Ordering::Relaxed){
   if let Some(&(real_bank,real_index))=table().get(index as usize){
    unsafe{wh(w+0x5c,real_bank);}
    if real_index&FAKE_FLAG!=0{
     let f=usize::from(real_index&!FAKE_FLAG);
     return if f<fakes_used(){fake_address(f)}else{0};
    }
    return original!(w,u32::from(real_bank),u32::from(real_index));
   }
  }
  original!(w,bank,index)
 }
 /// The category we are in, when the smithy window is building its list for it.
 fn entered_recipes(w:u32)->Option<&'static [crate::model::Recipe]>{
  let i=ENTERED.load(Ordering::Relaxed);if i==u32::MAX{return None}
  let c=categories().get(i as usize)?;
  (unsafe{rb(w+0x4c)}==c.menu&&unsafe{rb(w+0x4d)}==c.cat).then_some(c.recipes.as_slice())
 }
 /// Keep only the entries `keep` accepts in the built list (+0xCC, 6 bytes each,
 /// count +0x62; +0x68 holds the same count for the decoration list).
 fn filter_entries(w:u32,mut keep:impl FnMut(u32)->bool){
  let count=unsafe{rh(w+0x62)} as u32;let mut kept=0u32;
  for i in 0..count{
   let from=w+0xcc+i*6;
   if !keep(from){continue}
   if kept!=i{let to=w+0xcc+kept*6;unsafe{wr(to,rd(from));wh(to+4,rh(from+4));}}
   kept+=1;
  }
  unsafe{wh(w+0x62,kept as u16);if rh(w+0x68)==count as u16{wh(w+0x68,kept as u16);}}
  info!("[wishlist-smithy] list filtered: {} of {} kept (bank {})",kept,count,unsafe{rh(w+0x5c)});
 }
 // Weapon / armor list builder (rows from the source of bank +0x5C).
 #[forge::hook(offset=0x6f9438)]
 fn build_equipment(w:u32)->u32{
  if MIXED.load(Ordering::Relaxed)&&!BUILDING.load(Ordering::Relaxed)&&w==MIXED_WINDOW.load(Ordering::Relaxed){
   return build_mixed(w,&|w|original!(w));
  }
  let r=original!(w);
  let Some(recipes)=entered_recipes(w) else{return r};
  let base=forge::mem::text_addr();let bank=unsafe{rh(w+0x5c)};
  let record:extern "C" fn(u32,u32,u32)->u32=unsafe{core::mem::transmute(base+0x6f9658)};
  filter_entries(w,|e|{
   let (index,sub)=(unsafe{rh(e)},unsafe{rb(e+2)});
   let rec=record(w,u32::from(bank),u32::from(index));if !valid(rec){return false}
   let get:extern "C" fn(u32,u32)->u32=unsafe{core::mem::transmute(rd(rd(rec)+0x18))};
   let id=get(rec,u32::from(sub));
   recipes.iter().any(|x|u16::from(x.kind)==bank&&u32::from(x.id)==id)
  });
  r
 }
 // Decoration list builder: entry = index of the decoration recipe.
 #[forge::hook(offset=0x6f2db0)]
 fn build_decorations(w:u32)->u32{
  let r=original!(w);
  let Some(recipes)=entered_recipes(w) else{return r};
  let decorations:alloc::vec::Vec<&crate::model::Recipe>=crate::generated::RECIPES.iter().filter(|x|x.kind==25).collect();
  filter_entries(w,|e|{
   let index=unsafe{rh(e)} as usize;
   decorations.get(index).is_some_and(|d|recipes.iter().any(|x|x==*d))
  });
  r
 }
 pub fn install(base:u32)->bool{
  if unsafe{rd(base+0x6f9438)}!=0xe92d4ff0||unsafe{rd(base+0x6f2db0)}!=0xe92d4ff0||unsafe{rd(base+0x6f9658)}!=0xe92d4800{return false}
  forge::install_hook!(base,build_equipment);forge::install_hook!(base,build_decorations);forge::install_hook!(base,record_lookup);
  if unsafe{rd(base+0x6f8648)}==0xe92d4ff0{forge::install_hook!(base,row_display);}else{error!("[wishlist-smithy] row display signature rejected");}
  if unsafe{rd(base+0x6f53e4)}==0xe92d4ff0&&unsafe{rd(base+0x70301c)}==0xe92d4bf0{forge::install_hook!(base,row_fill);}else{error!("[wishlist-smithy] level-up signatures rejected");}
  if unsafe{rd(base+0x6f8e48)}==0xe92d4ff0{forge::install_hook!(base,selection_display);}else{error!("[wishlist-smithy] selection display signature rejected");}
  true
 }
 /// The help-bar text while the cursor is on our button.
 /// Read live (also from inside the game's help call, which runs right after the
 /// cursor moves and before our frame update) so the bar never shows the game's
 /// text for a frame.
 pub fn help()->Option<&'static str>{
  let base=forge::mem::text_addr();
  let Some(w)=window(base) else{return None};
  let on=unsafe{rb(w+4)}==STATE_TOP&&unsafe{rh(w+0x2d14)}==KIND_TOP&&unsafe{rh(w+0x1f64+0x14)}==GAME_ENTRIES+1
   &&unsafe{rb(w+0x1f64+0xd)}==OUR_INDEX&&unsafe{rh(w+0x1f64+0x10)}==0;
  if !on{return None}
  Some(DESCS[(LANG.load(Ordering::Relaxed) as usize).min(8)])
 }
}
#[cfg(not(test))]pub use native::{update,update_list,help,install,own_list,retitle,level_up_commit};
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn pages_of_seven(){
  assert_eq!(page_range(10,7,0),0..7);assert_eq!(page_range(10,7,1),7..10);assert_eq!(page_range(3,3,0),0..3);assert_eq!(page_range(3,7,2),3..3);
  assert_eq!(category_of(25,0),Some((3,0)));assert_eq!(category_of(1,0),Some((1,0)));assert_eq!(category_of(3,2),None);
  assert_eq!(category_of(7,0),Some((0,0)));assert_eq!(category_of(17,4),Some((0,13)));assert_eq!(category_of(12,0),None);assert_eq!(category_of(22,0),None);
  assert_eq!(category_message(0,13),15);assert_eq!(category_message(1,4),0x15);assert_eq!(category_message(3,0),0x18);
 }
 #[test]fn widens_only_the_games_four_entry_first_menu(){
  assert_eq!(widened(1,7,4,4),Some((5,1,5)));
  assert_eq!(widened(1,7,5,5),None,"already ours");
  assert_eq!(widened(2,7,4,4),None,"category list");
  assert_eq!(widened(1,8,4,4),None,"other labels");
  assert_eq!(widened(1,7,7,14),None);
 }
}
