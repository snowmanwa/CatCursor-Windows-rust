# Native Windows PowerShell uses the installed Windows UI Automation
# assemblies. The exact candidate PID/path and real menuitem are verified.
param([Parameter(Mandatory)][int]$OwnerPid,[Parameter(Mandatory)][string]$ExpectedExe)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'hosted isolated account only'}
$p=Get-Process -Id $OwnerPid
if($p.HasExited -or ![string]::Equals([IO.Path]::GetFullPath($p.Path),[IO.Path]::GetFullPath($ExpectedExe),[StringComparison]::OrdinalIgnoreCase)){throw 'candidate PID/image identity mismatch'}
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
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
  if($item.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern,[ref]$invoke)){
   Write-Host "actual owned UIA menu invocation: $($item.Current.Name) PID=$OwnerPid"
   ([System.Windows.Automation.InvokePattern]$invoke).Invoke()
   exit 0
  }
  throw 'actual visible Settings menuitem lacks InvokePattern'
 }
 Start-Sleep -Milliseconds 125
}while($c.Elapsed.TotalSeconds -lt 8)
throw 'actual owned visible Settings menu item not observed; no global keyboard fallback'
