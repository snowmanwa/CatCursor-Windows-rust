# Native Windows PowerShell uses the installed Windows UI Automation
# assemblies. The exact candidate PID/path and real menuitem are verified.
param([int]$OwnerPid,[string]$ExpectedExe,[switch]$CompileOnly,[string]$ReadyFile,[string]$GoFile)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'hosted isolated account only'}
if(!$CompileOnly){
 $p=Get-Process -Id $OwnerPid
 if($p.HasExited -or ![string]::Equals([IO.Path]::GetFullPath($p.Path),[IO.Path]::GetFullPath($ExpectedExe),[StringComparison]::OrdinalIgnoreCase)){throw 'candidate PID/image identity mismatch'}
}
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -TypeDefinition @'
using System;using System.Runtime.InteropServices;
public static class V120ForegroundCheck {
 [DllImport("user32")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr w,out uint pid);
 public static uint Pid(){uint p;GetWindowThreadProcessId(GetForegroundWindow(),out p);return p;}
}
'@
# UIA did not expose the actual expected menu item. Use the documented
# MSAA object of a *visible candidate-owned foreground popup only*. No
# input injection, no foreground manipulation, no hidden App message.
Add-Type -AssemblyName Accessibility
$msaa=@'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using Accessibility;
public static class V120OwnedPopupAccessibility {
 delegate bool EnumProc(IntPtr hwnd,IntPtr arg);
 [StructLayout(LayoutKind.Sequential)] struct RECT {public int left,top,right,bottom;}
 [StructLayout(LayoutKind.Sequential)] struct POINT {public int x,y;}
 [DllImport("user32")] static extern bool EnumWindows(EnumProc p,IntPtr arg);
 [DllImport("user32")] static extern bool IsWindowVisible(IntPtr w);
 [DllImport("user32")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr w,out uint pid);
 [DllImport("user32",CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr w,StringBuilder name,int cap);
 [DllImport("user32")] static extern bool GetWindowRect(IntPtr w,out RECT r);
 [DllImport("user32")] static extern IntPtr WindowFromPoint(POINT p);
 [DllImport("oleacc.dll")] static extern int AccessibleObjectFromWindow(IntPtr hwnd,uint objId,ref Guid iid,[MarshalAs(UnmanagedType.Interface)]out object result);
 static string Class(IntPtr w){var b=new StringBuilder(256);GetClassNameW(w,b,b.Capacity);return b.ToString();}
 static uint PID(IntPtr w){uint p;GetWindowThreadProcessId(w,out p);return p;}
 static bool Match(string n){return n=="Settings..."||n=="Settings\u2026";}
 static object Prop(IAccessible a,string name,object child){return typeof(IAccessible).GetProperty(name).GetValue(a,new object[]{child});}
 static bool Available(IAccessible a,object child){try{int role=Convert.ToInt32(Prop(a,"accRole",child));int state=Convert.ToInt32(Prop(a,"accState",child));return role==0x0c&&(state&(1|0x8000|0x10000))==0;}catch{return false;}}
 static void Release(object a){if(a!=null&&Marshal.IsComObject(a))Marshal.ReleaseComObject(a);}
 public static int InvokeOwned(int pid){
  var popups=new List<IntPtr>();
  EnumWindows(delegate(IntPtr w,IntPtr arg){if(PID(w)==(uint)pid&&Class(w)=="#32768"){Console.WriteLine("owned popup hwnd="+w+" visible="+IsWindowVisible(w));if(IsWindowVisible(w))popups.Add(w);}return true;},IntPtr.Zero);
  uint foreground=PID(GetForegroundWindow());Console.WriteLine("MSAA visible owned popup count="+popups.Count+" foreground PID="+foreground+" expected="+pid);
  if(popups.Count!=1||foreground!=(uint)pid)return 42;
  IntPtr popup=popups[0];RECT r;if(!GetWindowRect(popup,out r)||r.right<=r.left||r.bottom<=r.top)return 42;
  var center=new POINT{x=(r.left+r.right)/2,y=(r.top+r.bottom)/2};
  if(PID(WindowFromPoint(center))!=(uint)pid){Console.WriteLine("owned popup is occluded at center");return 42;}
  bool accessible=false;
  foreach(uint objId in new[]{unchecked((uint)-4),unchecked((uint)-3)}){
   object raw=null;var iid=new Guid("618736E0-3C3D-11CF-810C-00AA00389B71");
   int hr=AccessibleObjectFromWindow(popup,objId,ref iid,out raw);
   if(hr!=0||!(raw is IAccessible)){Release(raw);continue;}
   accessible=true;var menu=(IAccessible)raw;
   try{
    int n=menu.accChildCount;Console.WriteLine("MSAA actual owned menu child count="+n);
    if(n<1||n>64)continue;
    for(int i=1;i<=n;i++){
     object child=null;
     try{
      string name=Prop(menu,"accName",i) as string;Console.WriteLine("MSAA owned menu item: "+name);
      if(Match(name)&&Available(menu,i)&&PID(GetForegroundWindow())==(uint)pid&&IsWindowVisible(popup)){menu.accDoDefaultAction(i);return 0;}
      try{child=Prop(menu,"accChild",i);}catch{}
      var acc=child as IAccessible;
      if(acc!=null&&Match(Prop(acc,"accName",0) as string)&&Available(acc,0)&&PID(GetForegroundWindow())==(uint)pid&&IsWindowVisible(popup)){acc.accDoDefaultAction(0);return 0;}
     }catch(Exception e){Console.WriteLine("MSAA inaccessible child "+i+": "+e.GetType().Name);}finally{if(!Object.ReferenceEquals(child,raw))Release(child);}
    }
   }finally{Release(raw);}
  }
  return accessible?43:42;
 }
}
'@
Add-Type -TypeDefinition $msaa -ReferencedAssemblies @([Accessibility.IAccessible].Assembly.Location,'System.dll','System.Core.dll')
if($CompileOnly){Write-Host 'MSAA_UIA_HELPERS_COMPILE_ONLY_PASS';exit 0}
if(!$ReadyFile -or !$GoFile){throw 'coordinated isolated menu probe paths required'}
[IO.File]::WriteAllText($ReadyFile,'ready')
$wait=[Diagnostics.Stopwatch]::StartNew()
while(!(Test-Path -LiteralPath $GoFile)){if($wait.Elapsed.TotalSeconds -gt 15 -or $p.HasExited){throw 'did not receive actual tray event signal'};Start-Sleep -Milliseconds 40}
$pidCondition=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ProcessIdProperty,$OwnerPid)
$menuCondition=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ControlTypeProperty,[System.Windows.Automation.ControlType]::MenuItem)
$name1=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty,("Settings"+[char]0x2026))
$name2=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty,'Settings...')
$nameAny=[System.Windows.Automation.OrCondition]::new([System.Windows.Automation.Condition[]]@($name1,$name2))
$want=[System.Windows.Automation.AndCondition]::new([System.Windows.Automation.Condition[]]@($pidCondition,$menuCondition,$nameAny))
$root=[System.Windows.Automation.AutomationElement]::RootElement
$c=[Diagnostics.Stopwatch]::StartNew()
do{
 if($p.HasExited){throw 'app exited while menu open'}
 $found=@()
 try{
  $top=$root.FindAll([System.Windows.Automation.TreeScope]::Children,$pidCondition)
  foreach($w in $top){
   $q=$w.FindAll([System.Windows.Automation.TreeScope]::Descendants,$want)
   foreach($item in $q){if($item.Current.IsEnabled -and !$item.Current.IsOffscreen -and $item.Current.ProcessId -eq $OwnerPid){$found+=$item}}
  }
 }catch [System.Windows.Automation.ElementNotAvailableException]{}
 if($found.Count -gt 1){throw 'ambiguous owned Settings menu entries'}
 if($found.Count -eq 1){
  $item=$found[0];$invoke=$null
  if([V120ForegroundCheck]::Pid() -eq $OwnerPid -and $item.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern,[ref]$invoke)){
   Write-Host "actual owned UIA menu invocation: $($item.Current.Name) PID=$OwnerPid"
   ([System.Windows.Automation.InvokePattern]$invoke).Invoke()
   exit 0
  }
  Write-Host 'actual UIA item not foreground/invokable; checking MSAA without focus manipulation'
  break
 }
 Start-Sleep -Milliseconds 125
}while($c.Elapsed.TotalSeconds -lt 3)
$code=[V120OwnedPopupAccessibility]::InvokeOwned($OwnerPid)
if($code -eq 0){Write-Host 'actual owned MSAA Settings menu default action invoked';exit 0}
if($code -eq 42){Write-Host 'UNTESTED_HOSTED_MENU: no demonstrably visible foreground owned popup/accessibility object';exit 42}
throw 'actual owned accessible menu was observed without an available exact Settings element; inspect item log'
