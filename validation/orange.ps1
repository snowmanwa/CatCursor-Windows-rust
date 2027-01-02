$ErrorActionPreference='Stop'
function sub([string]$path,[string]$old,[string]$new,[int]$n=1){$f=(Resolve-Path $path).Path;$t=[IO.File]::ReadAllText($f);if(([regex]::Matches($t,[regex]::Escape($old))).Count -ne $n){throw "wrong experimental patch target $path $old"};[IO.File]::WriteAllText($f,$t.Replace($old,$new),[Text.UTF8Encoding]::new($false))}
sub src/fun_pose.rs 'WallScratch=>coat==0' 'WallScratch=>(coat==0 || (cfg!(test) && coat==1))'
sub src/fun_pose_pounce.rs 'coat!=0||' '!(coat==0 || (cfg!(test) && coat==1))||'
sub src/fun_pose_pounce.rs 'skin_at(0).ok_or("pounce skin unavailable")' 'skin_at(coat as usize).ok_or("pounce skin unavailable")' 2
sub src/fun_pose_tail.rs 'coat!=0||' '!(coat==0 || (cfg!(test) && coat==1))||'
sub src/fun_pose_tail.rs 'skin_at(0).ok_or("tail chase skin unavailable")' 'skin_at(coat as usize).ok_or("tail chase skin unavailable")'
sub src/wall_pose.rs 'coat!=0||' '!(coat==0 || (cfg!(test) && coat==1))||'
sub src/wall_pose.rs 'pub fn wall_contact_x(base:&[f64;70],t:' 'pub fn wall_contact_x(base:&[f64;70],coat:u8,t:'
sub src/wall_pose.rs 'pose_on_wall(base,0,t,side)?;let spec=crate::animals_gen::skin_at(0)' 'pose_on_wall(base,coat,t,side)?;let spec=crate::animals_gen::skin_at(coat as usize)'
sub src/motion.rs 'wall_contact_x(&base,0.5,side,scale)' 'wall_contact_x(&base,self.coat,0.5,side,scale)'
