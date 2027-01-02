#[cfg(test)]
pub(super) fn proof(base:&[f64;70],actual:&[f64;70],spec:&AnimalSpec,path:&FunTrajectory,u:f64)->serde_json::Value{
 let sk=re::solveSkeleton(&as_pose(actual),spec,None);let s=path.sample(u);let g=targets(base,path,spec,u).expect("actual pounce goals");let sh=shift(path,u);
 let v=|x:Vec3|[x.x,x.y,x.z];
 let feet=(0..4).map(|i|{
  let p=bottom(&sk,spec,i);let target=g[i];let l=node(&sk,i);let joint=if target.paw_center{l.paw}else{p};
  serde_json::json!({"leg":i,"phase":format!("{:?}",s.feet[i]),"grounded":s.feet[i].grounded(),"world_contact":v(p+sh),"world_target":v(target.point+sh),
  "target_kind":if target.paw_center{"airborne_actual_joint"}else{"actual_foot_bottom"},"world_target_actual":v(joint+sh),"error":len3(joint-target.point),
  "reach":ratio(&sk,spec,i),"hip":v(l.hip+sh),"knee":v(l.knee+sh),"paw":v(l.paw+sh)})
 }).collect::<Vec<_>>();
 serde_json::json!({"u":u,"ideal_anchor":s.path.anchor_px,"draw_anchor":s.path.draw_anchor_px,"velocity":s.path.velocity_px_s,"world_yaw":s.path.yaw,
 "feet":feet,"pelvis":v(sk.pelvis+sh),"chest":v(sk.chest+sh),"head":v(sk.head+sh),"torso_len":len3(sk.chest-sk.pelvis),
 "root_y":actual[1],"root_squash":actual[7],"native_rig_k":path.k,"native_body_ground_length":path.body_length_ground})
}

