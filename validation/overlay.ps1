param([string]$fixtures)
$ErrorActionPreference='Stop'
$enc=[Text.UTF8Encoding]::new($false)
function append([string]$f,[string]$s){[IO.File]::AppendAllText((Resolve-Path $f).Path,[Environment]::NewLine+$s+[Environment]::NewLine,$enc)}
foreach($n in @('helpers','groom','pounce','tail','wall')){Copy-Item "$fixtures/qa_$n.rs" "src/qa_$n.rs";$vis=if($n -eq 'helpers'){'pub(crate) '}else{''};append 'src/motion.rs' ('#[cfg(test)] #[path="qa_'+$n+'.rs"] '+$vis+'mod cp_qa_'+$n+';')}
append 'src/fun_pose.rs' (Get-Content "$fixtures/qa_groom_geometry.rs" -Raw)
if(!(Select-String -Path 'src/fun_pose_pounce.rs' -Pattern '^pub\(super\) fn proof\(' -Quiet)){append 'src/fun_pose_pounce.rs' (Get-Content "$fixtures/qa_pounce_geometry.rs" -Raw)}
if(!(Select-String -Path 'src/fun_pose_tail.rs' -Pattern '^pub\(super\) fn proof\(' -Quiet)){append 'src/fun_pose_tail.rs' (Get-Content "$fixtures/qa_tail_geometry.rs" -Raw)}
if(!(Select-String -Path 'src/wall_pose.rs' -Pattern '^pub\(crate\) fn proof\(' -Quiet)){append 'src/wall_pose.rs' (Get-Content "$fixtures/qa_wall_geometry.rs" -Raw)}
if(!(Select-String -Path 'src/fun_pose.rs' -Pattern '^pub\(crate\) fn pounce_proof\(' -Quiet)){append 'src/fun_pose.rs' '#[cfg(test)] pub(crate) fn pounce_proof(base:&[f64;70],q:&[f64;70],spec:&crate::rig_engine::AnimalSpec,path:&crate::motion::FunTrajectory,t:f64)->serde_json::Value{pounce::proof(base,q,spec,path,t)}'}
if(!(Select-String -Path 'src/fun_pose.rs' -Pattern '^pub\(crate\) fn natural_tail_proof\(' -Quiet)){append 'src/fun_pose.rs' '#[cfg(test)] pub(crate) fn natural_tail_proof(base:&[f64;70],q:&[f64;70],spec:&crate::rig_engine::AnimalSpec,path:&crate::motion::FunTrajectory,t:f64)->Result<serde_json::Value,String>{tail::proof(base,q,spec,path,t)}'}
append 'src/motion.rs' '#[cfg(test)] impl Motion {pub(crate) fn qa_active_action(&self)->Option<crate::fun_pose::Action>{self.fun.map(|f|f.action)}}'
append 'src/pet.rs' '#[cfg(test)] impl Pet {pub(crate) fn qa_active_action(&self)->Option<crate::fun_pose::Action>{self.motion.qa_active_action()}}'
append 'src/app.rs' (Get-Content "$fixtures/qa_app_optin.rs" -Raw)
