#[cfg(test)]
pub(crate) fn proof(base:&[f64;70],q:&[f64;70],spec:&AnimalSpec,t:f64,side:i8)->serde_json::Value{
 let sk=re::solveSkeleton(&pose_from(q),spec,None);let sk0=re::solveSkeleton(&pose_from(base),spec,None);
 let g=v3(0.,1.,0.);let n=v3(-f64::from(side),0.,0.);
 let ear_top=re::project(sk.earL.tip).y.min(re::project(sk.earR.tip).y);
 let arm_top=(0..2).map(|j|{let nd=node(&sk,j);let up=v3(0.,re::CE,-re::SE);re::project(nd.foot+foot_support(&sk,&nd,spec,up)).y}).fold(f64::NEG_INFINITY,f64::max);
 let feet=(0..4).map(|j|{
  let nd=node(&sk,j);let (grasp,release,land)={let(_,a,b,c)=fore_window(j.min(1),side);(a,b,c)};
  let hold=j<2&&t>=grasp&&t<=release;
  let floor=j>=2&&t>=APPROACH_END&&t<=RESET_START||j<2&&t>=land&&t<=RESET_START;
  let target=if hold{wall_point(base,side,j)}else if j>=2{rear_point(base,side,j)}else{let p=plan(base,spec,side);p.front_floor[j]};
  let normal=if hold{n}else{g};let contact=surface(&sk,j,spec,normal);let err=len3(contact-target);
  let reach=len3(inverse_vector(&sk.F,nd.paw-nd.hip))/(if j<2{spec.upper+spec.fore}else{spec.thigh+spec.shin});
  serde_json::json!({"index":j,"wall":hold,"floor":floor,"contact":[contact.x,contact.y,contact.z],"projected":[re::project(contact).x,re::project(contact).y],"goal":[target.x,target.y,target.z],
   "contact_error":err,"reach":reach,"hip":[nd.hip.x,nd.hip.y,nd.hip.z],"paw":[nd.paw.x,nd.paw.y,nd.paw.z],"knee":[nd.knee.x,nd.knee.y,nd.knee.z]})
 }).collect::<Vec<_>>();
 serde_json::json!({"u":t,"phase":phase(t),"torso":len3(sk.chest-sk.pelvis),"torso_ratio":len3(sk.chest-sk.pelvis)/len3(sk0.chest-sk0.pelvis),
  "chest":[sk.chest.x,sk.chest.y,sk.chest.z],"pelvis":[sk.pelvis.x,sk.pelvis.y,sk.pelvis.z],"head":[sk.head.x,sk.head.y,sk.head.z],
  "projected_forepaws_above_ears":ear_top-arm_top,
  "forepaw_contact_vertical_separation":(re::project(surface(&sk,0,spec,n)).y-re::project(surface(&sk,1,spec,n)).y).abs(),"feet":feet})
}
