#[cfg(test)]
pub(super) fn proof(base:&[f64;70],actual:&[f64;70],spec:&AnimalSpec,path:&FunTrajectory,u:f64)->Result<serde_json::Value,String>{
 let sk=re::solveSkeleton(&as_pose(actual),spec,None);let sample=path.sample(u);let (_,goals)=build_pose(base,spec,path,u)?;
 let sh=shift(path,u);let v=|p:Vec3|[p.x,p.y,p.z];let catch=path.catch_foot.unwrap();
 let feet=(0..4).map(|i|{
  let p=bottom(&sk,spec,i);let l=node(&sk,i);let g=goals[i];
  serde_json::json!({"leg":i,"phase":format!("{:?}",sample.feet[i]),"grounded":sample.feet[i].grounded(),"world_contact":v(p+sh),"world_target":v(g.target+sh),"error":len3(p-g.target),"reach":ratio(&sk,spec,i),"swing_correction":g.correction,"hip":v(l.hip+sh),"knee":v(l.knee+sh),"paw":v(l.paw+sh)})
 }).collect::<Vec<_>>();
 let tip=sk.tail[(spec.tailN.round()as usize).clamp(1,12)];let paw=bottom(&sk,spec,catch);
 let t=re::project(tip);let c=re::project(sk.chest);
 Ok(serde_json::json!({"u":u,"ideal_anchor":sample.path.anchor_px,"draw_anchor":sample.path.draw_anchor_px,"velocity":sample.path.velocity_px_s,"world_yaw":sample.path.yaw,"feet":feet,
 "pelvis":v(sk.pelvis+sh),"chest":v(sk.chest+sh),"head":v(sk.head+sh),"tail_tip":v(tip+sh),"tail_segments":sk.tail.map(|p|v(p+sh)),"catch_contact":catch_active(sample.feet[catch]),"catch_foot":catch,"catch_gap":len3(paw-contact(&sk,spec)),"catch_tip_lateral":(t.x-c.x).abs(),"catch_tip_projection":[t.x,t.y,t.depth],"head_projection":[re::project(sk.head).x,re::project(sk.head).y],
 "root_y":actual[1],"root_squash":actual[7],"native_rig_k":path.k,"native_body_ground_length":path.body_length_ground}))
}

