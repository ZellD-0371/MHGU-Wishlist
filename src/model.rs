extern crate alloc;
use alloc::{vec::Vec,string::String,format};
pub const CAPACITY:usize=48;
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
pub struct Material{pub id:u16,pub count:u32}
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
pub struct Recipe{pub kind:u8,pub id:u16,pub level:u8,pub materials:[Material;4],pub group:u16,pub points:u16}
impl Recipe{
 pub fn valid(&self)->bool{matches!(self.kind,1..=5|7..=25)&&self.id>0&&self.level<=32&&self.materials.iter().all(|m|m.id<2992&&m.count<=999&&(m.id!=0||m.count==0))&&(self.materials.iter().any(|m|m.id>0&&m.count>0)||self.group>0&&self.points>0)}
 pub fn ready(&self,stock:&[u32;4096],provisions:&[(u16,u16,[u16;3])])->bool{
  if !self.valid(){return false}
  let required=self.totals();
  if required.iter().any(|m|stock[m.id as usize]<(m.count as u32)){return false}
  if self.group==0{return true}
  // Explicit recipe items are consumed first; those same units cannot also pay points.
  let value:u32=provisions.iter().filter(|p|p.2.contains(&self.group)).map(|p|{
   let used=required.iter().find(|m|m.id==p.0).map_or(0,|m|m.count as u32);
   stock[p.0 as usize].saturating_sub(used)*p.1 as u32
  }).sum();value>=self.points as u32
 }
 pub fn totals(&self)->Vec<Material>{let mut out:Vec<Material>=Vec::new();for m in self.materials.iter().filter(|m|m.id>0&&m.count>0){if let Some(v)=out.iter_mut().find(|v|v.id==m.id){v.count+=m.count}else{out.push(*m)}}out}
}
#[derive(Clone,Copy,Default)]
pub struct Entry{pub recipe:Recipe,pub ready:Option<bool>}
#[derive(Clone)]
pub struct List{pub quest_icons:bool,pub quest_field:bool,pub smithy_button:bool,pub diagnostics:bool,pub registration:[u8;CAPACITY],pub slots:[Option<Entry>;CAPACITY],pub language:usize,pub costs:[u32;CAPACITY],pub open_sound:u32,pub layout:usize,pub ui_scale:u16,pub pad_bindings:[u32;crate::binding_model::COUNT],pub key_bindings:[u32;crate::binding_model::COUNT]}
impl Default for List{fn default()->Self{Self{quest_icons:true,quest_field:false,smithy_button:true,diagnostics:false,registration:[0;CAPACITY],slots:[None;CAPACITY],language:0,costs:[0;CAPACITY],open_sound:1,layout:0,ui_scale:100,pad_bindings:crate::binding_model::DEFAULT_PAD,key_bindings:crate::binding_model::DEFAULT_KEYS}}}
impl List{
 pub fn copy_preferences(&mut self,settings:&Self){self.quest_icons=settings.quest_icons;self.quest_field=settings.quest_field;self.smithy_button=settings.smithy_button;self.diagnostics=settings.diagnostics;self.open_sound=settings.open_sound;self.pad_bindings=settings.pad_bindings;self.key_bindings=settings.key_bindings;self.language=settings.language;self.layout=settings.layout;self.ui_scale=settings.ui_scale;}
 pub fn reset_preferences(&mut self){self.copy_preferences(&Self::default());}
 pub fn insert(&mut self,slot:usize,recipe:Recipe)->Result<(),&'static str>{
  if slot>=CAPACITY||!recipe.valid(){return Err("invalid")}
  if self.slots.iter().enumerate().any(|(i,e)|i!=slot&&e.is_some_and(|e|e.recipe==recipe)){return Err("duplicate")}
  self.slots[slot]=None;self.registration[slot]=0;self.normalize_registration();self.registration[slot]=self.slots.iter().enumerate().filter(|(i,e)|*i!=slot&&e.is_some()).count() as u8+1;
  self.slots[slot]=Some(Entry{recipe,ready:None});Ok(())
 }
 pub fn normalize_registration(&mut self){
  let mut ids:Vec<usize>=(0..CAPACITY).filter(|i|self.slots[*i].is_some()).collect();ids.sort_by_key(|i|(self.registration[*i],*i));
  self.registration.fill(0);for (rank,i) in ids.into_iter().enumerate(){self.registration[i]=(rank+1) as u8;}
 }
 pub fn compact(&mut self){
  let mut write=0;for read in 0..CAPACITY{if self.slots[read].is_some(){if write!=read{self.slots[write]=self.slots[read].take();self.costs[write]=self.costs[read];self.registration[write]=self.registration[read];}write+=1;}}
  for i in write..CAPACITY{self.slots[i]=None;self.costs[i]=0;self.registration[i]=0;}self.normalize_registration();
 }
 pub fn register(&mut self,slot:usize,recipe:Recipe,cost:u32)->Result<usize,&'static str>{
  // Display placement is explicit; chronological order still treats replacement as new.
  self.insert(slot,recipe)?;self.costs[slot]=cost;Ok(slot)
 }
 pub fn remove_slot(&mut self,slot:usize){if slot<CAPACITY{self.slots[slot]=None;self.costs[slot]=0;self.registration[slot]=0;self.normalize_registration();}}
 pub fn sort_display(&mut self,criterion:usize,category:usize,stock:&[u32;4096],known:bool,provisions:&[(u16,u16,[u16;3])])->Result<(),&'static str>{
  if criterion>2||category>5{return Err("invalid")}if criterion!=0&&!known{return Err("inventory")}
  self.compact();let mut ids:Vec<usize>=(0..CAPACITY).filter(|i|self.slots[*i].is_some()).collect();
  // Snapshot each readiness value once; never reserve shared materials across recipes.
  let ready:[bool;CAPACITY]=core::array::from_fn(|i|criterion!=0&&self.slots[i].is_some_and(|e|e.recipe.ready(stock,provisions)));
  // Material status always wins. Category preference applies only to that
  // preferred status group; the opposite group stays in registration order.
  ids.sort_by_key(|i|{let r=self.slots[*i].unwrap().recipe;let other_status=match criterion{1=>!ready[*i],2=>ready[*i],_=>false};let other_kind=criterion!=0&&!other_status&&category!=0&&!crate::sorting::preferred(r.kind,category);(other_status,other_kind,self.registration[*i])});
  let before=self.clone();self.slots.fill(None);self.costs.fill(0);self.registration.fill(0);
  for (at,i) in ids.into_iter().enumerate(){self.slots[at]=before.slots[i];self.costs[at]=before.costs[i];self.registration[at]=before.registration[i];}Ok(())
 }
 pub fn poll(&mut self,stock:&[u32;4096],provisions:&[(u16,u16,[u16;3])])->Vec<usize>{
  let mut events=Vec::new();for (i,e) in self.slots.iter_mut().enumerate(){if let Some(e)=e{
   let ready=e.recipe.ready(stock,provisions);
   if e.ready==Some(false)&&ready{events.push(i)}e.ready=Some(ready);
  }}events
 }
 /// Materials that were short and increased between two inventory reads, for recipes
 /// known not to be ready: (slot, material, have, need), one per slot. Reaching the
 /// full count is reported too (have capped at need): the recipe may still lack other
 /// materials; when it does not, the ready notice replaces this one.
 pub fn progress(&self,old:&[u32;4096],new:&[u32;4096])->Vec<(usize,u16,u32,u32)>{
  let mut out=Vec::new();
  for (i,e) in self.slots.iter().enumerate(){let Some(e)=e else{continue};if e.ready!=Some(false){continue}
   if let Some(m)=e.recipe.totals().into_iter().find(|m|{let (o,n)=(old[m.id as usize],new[m.id as usize]);n>o&&o<m.count}){out.push((i,m.id,new[m.id as usize].min(m.count),m.count));}
  }out
 }
 pub fn totals(&self)->Vec<Material>{let mut out:Vec<Material>=Vec::new();for e in self.slots.iter().flatten(){for m in e.recipe.totals(){if let Some(v)=out.iter_mut().find(|v|v.id==m.id){v.count+=m.count}else{out.push(m)}}}out.sort_by_key(|m|m.id);out}
 #[cfg_attr(not(test),allow(dead_code))] // used by the host checks in tools/
 pub fn ordered_totals(&self,stock:&[u32;4096],known:bool)->Vec<Material>{let mut out=self.totals();if known{out.sort_by_key(|m|(stock[m.id as usize]>=m.count,m.id));}out}
 pub fn remove_completed(&mut self,kind:u8,id:u16,level:u8)->bool{let mut changed=false;for i in 0..CAPACITY{if self.slots[i].is_some_and(|e|e.recipe.kind==kind&&e.recipe.id==id&&e.recipe.level==level){self.slots[i]=None;self.costs[i]=0;self.registration[i]=0;changed=true;}}if changed{self.normalize_registration();}changed}
 /// Entries in `self` that `next` no longer has: (slot, entry, cost, registration rank).
 pub fn removed_in(&self,next:&Self)->Vec<(usize,Entry,u32,u8)>{
  (0..CAPACITY).filter_map(|i|{let e=self.slots[i]?;(!next.slots.iter().flatten().any(|n|n.recipe==e.recipe)).then_some((i,e,self.costs[i],self.registration[i]))}).collect()
 }
 /// This list with `removed` put back (their own slot when free, else the
 /// first free one; skipped when already present or the list is full).
 pub fn with_restored(&self,removed:&[(usize,Entry,u32,u8)])->Self{
  let mut out=self.clone();
  for &(slot,e,cost,rank) in removed{
   if out.slots.iter().flatten().any(|n|n.recipe==e.recipe){continue}
   let Some(i)=(if out.slots[slot].is_none(){Some(slot)}else{out.slots.iter().position(|s|s.is_none())}) else{continue};
   out.slots[i]=Some(e);out.costs[i]=cost;out.registration[i]=rank;
  }
  out.normalize_registration();out
 }
 pub fn registered(&self,recipe:Recipe)->Option<usize>{self.slots.iter().position(|e|e.is_some_and(|e|e.recipe==recipe))}
 #[cfg_attr(not(test),allow(dead_code))] // used by the host checks in tools/
 pub fn requiring_material(&self,id:u16)->Vec<usize>{
  self.slots.iter().enumerate().filter_map(|(slot,entry)|entry.filter(|e|e.recipe.materials.iter().any(|m|m.id==id&&m.count>0)).map(|_|slot)).collect()
 }
 pub fn encode(&self)->String{
  let mut s=format!("version=1\ninitialized=1\nlanguage={}\nopen_sound={}\nlayout={}\nui_scale={}\ndiagnostics={}\nquest_icons={}\nquest_field={}\nsmithy_button={}\n",self.language,self.open_sound,self.layout,self.ui_scale,u8::from(self.diagnostics),u8::from(self.quest_icons),u8::from(self.quest_field),u8::from(self.smithy_button));
  for i in 0..crate::binding_model::COUNT{s.push_str(&format!("pad_binding{}={}\nkey_binding{}={}\n",i,self.pad_bindings[i],i,self.key_bindings[i]));}
  self.append_entries(&mut s);s
 }
 pub fn encode_character(&self)->String{let mut s=String::from("version=1\ninitialized=1\n");self.append_entries(&mut s);s}
 fn append_entries(&self,s:&mut String){
  for (i,e) in self.slots.iter().enumerate(){if let Some(e)=e{let r=e.recipe;s.push_str(&format!("slot{}={},{},{},{},{}",i,r.kind,r.id,r.level,r.group,r.points));for m in r.materials{s.push_str(&format!(",{},{}",m.id,m.count))}s.push('\n');s.push_str(&format!("cost{}={}\nregistration{}={}\n",i,self.costs[i],i,self.registration[i]));}}
 }
 pub fn decode(text:&str)->Result<Self,()>{
  if !text.lines().any(|l|l=="version=1"){return Err(())}let mut list=Self::default();let mut ranks=[None;CAPACITY];
  for line in text.lines(){let Some((key,value))=line.split_once('=') else{continue};
   if let Some(i)=key.strip_prefix("pad_binding"){if let Ok(i)=i.parse::<usize>(){if i<crate::binding_model::COUNT{if let Ok(v)=value.parse::<u32>(){if v>0&&v&!crate::binding_model::PAD_MASK==0{list.pad_bindings[i]=v;}}}}}
   if let Some(i)=key.strip_prefix("key_binding"){if let Ok(i)=i.parse::<usize>(){if i<crate::binding_model::COUNT{if let Ok(v)=value.parse::<u32>(){if crate::binding_model::valid_key(v){list.key_bindings[i]=v;}}}}}
   if let Some(i)=key.strip_prefix("registration"){let i:usize=i.parse().map_err(|_|())?;if i>=CAPACITY||ranks[i].is_some(){return Err(())}let rank:u8=value.parse().map_err(|_|())?;if rank==0||rank>48{return Err(())}ranks[i]=Some(rank);}
   if key=="diagnostics"{list.diagnostics=match value{"0"=>false,"1"=>true,_=>return Err(())};}
   if key=="quest_icons"{list.quest_icons=match value{"0"=>false,"1"=>true,_=>return Err(())};}
   if key=="quest_field"{list.quest_field=match value{"0"=>false,"1"=>true,_=>return Err(())};}
   if key=="smithy_button"{list.smithy_button=match value{"0"=>false,"1"=>true,_=>return Err(())};}
   if key=="layout"{list.layout=value.parse().map_err(|_|())?;if list.layout>=3{return Err(())}}
   if key=="ui_scale"{list.ui_scale=value.parse().map_err(|_|())?;if !(50..=100).contains(&list.ui_scale){return Err(())}}
   if key=="open_sound"{list.open_sound=value.parse().map_err(|_|())?;}
   if key=="language"{list.language=value.parse().map_err(|_|())?;if list.language>=9{return Err(())}}
   if let Some(slot)=key.strip_prefix("cost"){let i:usize=slot.parse().map_err(|_|())?;if i>=CAPACITY{return Err(())}list.costs[i]=value.parse().map_err(|_|())?;}
   if let Some(slot)=key.strip_prefix("slot"){
    let i:usize=slot.parse().map_err(|_|())?;if i>=CAPACITY||list.slots[i].is_some(){return Err(())}
    let v:Vec<u16>=value.split(',').map(|s|s.parse::<u16>()).collect::<Result<_,_>>().map_err(|_|())?;
    if v.len()!=13||v[0]>255||v[2]>255{return Err(())}
    let r=Recipe{kind:v[0] as u8,id:v[1],level:v[2] as u8,group:v[3],points:v[4],materials:core::array::from_fn(|n|Material{id:v[5+n*2],count:v[6+n*2] as u32})};
    list.insert(i,r).map_err(|_|())?;
   }
  }
  let explicit=ranks.iter().any(Option::is_some);if explicit{let mut used=[false;49];for i in 0..CAPACITY{if list.slots[i].is_some(){let rank=ranks[i].ok_or(())?;if used[rank as usize]{return Err(())}used[rank as usize]=true;list.registration[i]=rank;}else if ranks[i].is_some(){return Err(())}}}
  else{for i in 0..CAPACITY{if list.slots[i].is_some(){list.registration[i]=(i+1) as u8;}}}list.normalize_registration();Ok(list)
 }
}
