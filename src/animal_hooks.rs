//! Registry only admits hooks which cover every upstream required capability.
#[path="new_cats.rs"] mod new_cats;
use new_cats::{SILVER,DEVON,LONGHAIR};
pub(crate) use new_cats::ccpack_paint;
use crate::{animals_gen::SkinDef,rig_engine::AnimalHooks,species_hooks::{CALICO,GOLDEN},panda_hooks::{PANDA,MAODIE},dog_exact::DOG,retriever_exact::RETRIEVER,small_exact::{HAMSTER,RABBIT}};
struct StandardHooks;
static STANDARD:StandardHooks=StandardHooks;
impl AnimalHooks for StandardHooks {}
pub fn hooks_for_skin(s:&SkinDef)->Option<&'static dyn AnimalHooks>{
 let h:&'static dyn AnimalHooks=match s.family{"standard"=>&STANDARD,"calico"=>&CALICO,"golden_shaded"=>&GOLDEN,"panda"=>&PANDA,"maodie"=>&MAODIE,"canine"=>&DOG,"canine_upstream"=>&RETRIEVER,"hamster"=>&HAMSTER,"rabbit"=>&RABBIT,"silver"=>&SILVER,"devon"=>&DEVON,"longhair"=>&LONGHAIR,_=>return None};
 if h.family()==s.family && s.jsHooks&!h.supports()==0{Some(h)}else{None}
}
#[cfg(test)]mod tests{use super::*;use crate::animals_gen::all_skins;#[test]fn registry_fails_closed(){let rows=all_skins();for s in rows.iter(){let h=hooks_for_skin(s);assert!(h.is_some(),"{}",s.key);if let Some(h)=h{assert_eq!(h.family(),s.family);assert_eq!(s.jsHooks&!h.supports(),0);}}let mut s=rows[0];s.jsHooks=1024;assert!(hooks_for_skin(&s).is_none());s.jsHooks=0;s.family="unknown";assert!(hooks_for_skin(&s).is_none());}}
