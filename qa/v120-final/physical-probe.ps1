# ChasePaw v1.2 final17 real Windows cursor probe.
# Does not modify system cursors, registry or app settings. It uses whichever
# system scheme is currently active. Close via normal X; no admin needed.
param([switch]$CompileOnly,[string]$Out=(Join-Path $PSScriptRoot 'physical-cursor-proof'))
$ErrorActionPreference='Stop'
if($env:OS -ne 'Windows_NT'){throw 'Run on Windows desktop.'}
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
$src=@'
using System;
using System.IO;
using System.Drawing;
using System.Windows.Forms;
using System.Runtime.InteropServices;
using System.Globalization;
using System.Text;
public class CursorPane : Panel {
 [StructLayout(LayoutKind.Sequential)] struct POINT { public int x,y; }
 [StructLayout(LayoutKind.Sequential)] struct ICONINFO { public int isIcon; public uint x,y; public IntPtr mask,color; }
 [StructLayout(LayoutKind.Sequential)] struct BITMAP { public int type,width,height,widthBytes;public ushort planes,bpp;public IntPtr bits; }
 [DllImport("user32.dll")] static extern IntPtr LoadCursorW(IntPtr instance, IntPtr id);
 [DllImport("user32.dll")] static extern IntPtr SetCursor(IntPtr cursor);
 [DllImport("user32.dll")] static extern IntPtr GetCursor();
 [DllImport("user32.dll")] static extern bool GetPhysicalCursorPos(out POINT p);
 [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr hwnd,ref POINT p);
 [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr hwnd);
 [DllImport("user32.dll")] static extern int GetSystemMetricsForDpi(int index,uint dpi);
 [DllImport("user32.dll")] static extern bool GetIconInfo(IntPtr h,out ICONINFO i);
 [DllImport("gdi32.dll")] static extern int GetObjectW(IntPtr h,int n,out BITMAP b);
 [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr h);
 const int WM_SETCURSOR=0x20, WM_DPICHANGED_AFTERPARENT=0x02E3;
 public int RoleId=32512;
 public string RoleName="Normal";
 public string Output;
 public bool Dark=false;
 public string LastSample="";
 public Point? LastClick=null;
 public event EventHandler SampleChanged;
 public CursorPane(){DoubleBuffered=true;BackColor=Color.FromArgb(245,246,248);Dock=DockStyle.Fill;TabStop=true;}
 protected override void WndProc(ref Message m){
  if(m.Msg==WM_SETCURSOR && (m.LParam.ToInt64()&65535)==1){
   // Shared system handle; leave lifetime and animation to Windows.
   IntPtr h=LoadCursorW(IntPtr.Zero,new IntPtr(RoleId));
   if(h!=IntPtr.Zero){SetCursor(h);m.Result=new IntPtr(1);return;}
  }
  base.WndProc(ref m);
  if(m.Msg==WM_DPICHANGED_AFTERPARENT)Invalidate();
 }
 protected override void OnPaint(PaintEventArgs e){
  base.OnPaint(e);
  Color fg=Dark?Color.White:Color.FromArgb(35,35,35);
  using(Pen p=new Pen(fg,1)){
   int x=Width/2,y=Height/2;
   e.Graphics.DrawLine(p,x-44,y,x-5,y);e.Graphics.DrawLine(p,x+5,y,x+44,y);
   e.Graphics.DrawLine(p,x,y-44,x,y-5);e.Graphics.DrawLine(p,x,y+5,x,y+44);
   e.Graphics.DrawRectangle(p,x-2,y-2,4,4);
   if(LastClick.HasValue){Point q=LastClick.Value;e.Graphics.DrawEllipse(p,q.X-4,q.Y-4,8,8);}
  }
  using(var brush=new SolidBrush(fg)){e.Graphics.DrawString("Place the active cursor hotspot at center, keep it still for animation.",Font,brush,10,10);}
 }
 protected override void OnMouseDown(MouseEventArgs e){base.OnMouseDown(e);LastClick=new Point(e.X,e.Y);Record("click",e.X,e.Y);Invalidate();}
 public void Record(string action,int clickX,int clickY){
  uint dpi=GetDpiForWindow(Handle);int mw=GetSystemMetricsForDpi(13,dpi),mh=GetSystemMetricsForDpi(14,dpi);
  IntPtr h=LoadCursorW(IntPtr.Zero,new IntPtr(RoleId));IntPtr actual=GetCursor();ICONINFO ii;
  int w=-1,hh=-1;uint hx=0,hy=0;
  if(h==IntPtr.Zero||!GetIconInfo(h,out ii))throw new InvalidOperationException("GetIconInfo failed.");
  try{BITMAP bm;if(ii.color!=IntPtr.Zero&&GetObjectW(ii.color,Marshal.SizeOf(typeof(BITMAP)),out bm)>0){w=bm.width;hh=Math.Abs(bm.height);}hx=ii.x;hy=ii.y;}
  finally{if(ii.color!=IntPtr.Zero&&!DeleteObject(ii.color))throw new InvalidOperationException("DeleteObject(color)");if(ii.mask!=IntPtr.Zero&&!DeleteObject(ii.mask))throw new InvalidOperationException("DeleteObject(mask)");}
  POINT pos,center=new POINT{x=Width/2,y=Height/2},click=new POINT{x=clickX,y=clickY};
  if(!GetPhysicalCursorPos(out pos)||!ClientToScreen(Handle,ref center)||!ClientToScreen(Handle,ref click))throw new InvalidOperationException("physical coordinate query failed");
  // MouseDown coordinates are translated to physical screen coordinates
  // in the per-monitor-aware process. Only same-event click vs actual
  // cursor position is meaningful; separately log target alignment.
  int clickDx=click.x-pos.x,clickDy=click.y-pos.y;
  int targetDx=click.x-center.x,targetDy=click.y-center.y;
  string row=String.Format(CultureInfo.InvariantCulture,"{0:o},{1},{2},{3},{4},{5},{6},{7},{8},{9},{10},{11},{12},{13},{14},{15},{16},{17},{18},{19},{20},{21}",DateTime.UtcNow,action,RoleName,RoleId,dpi,mw,mh,w,hh,hx,hy,actual==h,pos.x,pos.y,center.x,center.y,click.x,click.y,clickDx,clickDy,targetDx,targetDy);
  File.AppendAllText(Output,row+Environment.NewLine,Encoding.UTF8);
  LastSample=String.Format(CultureInfo.InvariantCulture,"{0}  DPI {1}  system {2}x{3}  native {4}x{5}  hotspot({6},{7})  click/physical delta ({8},{9})",RoleName,dpi,mw,mh,w,hh,hx,hy,clickDx,clickDy);
  var ev=SampleChanged;if(ev!=null)ev(this,EventArgs.Empty);
 }
}
public static class CursorProof {
 [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr c);
 [DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
 [DllImport("user32.dll")] static extern IntPtr GetThreadDpiAwarenessContext();
 [DllImport("user32.dll")] static extern bool AreDpiAwarenessContextsEqual(IntPtr a,IntPtr b);
 public static void Open(string output){
  // Must precede window creation; false can mean host already selected mode.
  bool pm=SetProcessDpiAwarenessContext(new IntPtr(-4));
  IntPtr previous=SetThreadDpiAwarenessContext(new IntPtr(-4));
  bool threadPm=AreDpiAwarenessContextsEqual(GetThreadDpiAwarenessContext(),new IntPtr(-4));
  Console.WriteLine("SetProcessDpiAwarenessContext(PMv2)="+pm+"; UI thread PMv2="+threadPm);
  if(previous==IntPtr.Zero||!threadPm)throw new InvalidOperationException("Unable to establish per-monitor v2 thread DPI awareness; cannot claim physical click alignment.");
  Form f=new Form{Text="ChasePaw physical cursor proof (read only)",Width=720,Height=440,StartPosition=FormStartPosition.CenterScreen};
  var bar=new FlowLayoutPanel{Dock=DockStyle.Top,Height=70,AutoSize=false,WrapContents=true};
  var roles=new ComboBox{DropDownStyle=ComboBoxStyle.DropDownList,Width=170};
  string[] names={"Normal","Link","Busy","Background","Unavailable","Precision","Text","Help","Handwriting","Alternate","Vertical","Horizontal","NWSE","NESW","Move","Pin","Person"};int[] ids={32512,32649,32514,32650,32648,32515,32513,32651,32631,32516,32645,32644,32642,32643,32646,32671,32672};
  roles.Items.AddRange(names);
  var dark=new CheckBox{Text="Dark background",AutoSize=true};
  var note=new Label{AutoSize=true,Text="Select role; hover center. Click to record coordinate, then hold still for timed capture."};
  var status=new Label{Dock=DockStyle.Bottom,Height=38,Text="Click center to record actual size, hotspot and physical click."};
  var pane=new CursorPane{Output=output};
  bar.Controls.Add(roles);bar.Controls.Add(dark);bar.Controls.Add(note);
  roles.SelectedIndexChanged+=(sender,e)=>{int i=roles.SelectedIndex;if(i<0)return;pane.RoleName=names[i];pane.RoleId=ids[i];pane.LastClick=null;pane.Invalidate();};
  dark.CheckedChanged+=(sender,e)=>{pane.Dark=dark.Checked;pane.BackColor=pane.Dark?Color.FromArgb(28,31,38):Color.FromArgb(245,246,248);pane.Invalidate();};
  pane.SampleChanged+=(sender,e)=>status.Text=pane.LastSample;
  roles.SelectedIndex=0;
  f.Controls.Add(pane);f.Controls.Add(status);f.Controls.Add(bar);
  try{Application.Run(f);}finally{SetThreadDpiAwarenessContext(previous);}
 }
}
'@
Add-Type -TypeDefinition $src -ReferencedAssemblies System.Windows.Forms,System.Drawing
if($CompileOnly){Write-Host 'Physical probe C# compiled; desktop interaction not run';return}
New-Item -Path $Out -ItemType Directory -Force|Out-Null
$csv=Join-Path $Out ('physical-hotspots-{0:yyyyMMdd-HHmmss}.csv' -f (Get-Date))
'utc,action,role,system_id,actual_window_dpi,metric_width,metric_height,native_width,native_height,hot_x,hot_y,current_handle_matches,screen_x,screen_y,target_x,target_y,click_screen_x,click_screen_y,click_physical_dx,click_physical_dy,click_target_dx,click_target_dy'|Set-Content -Encoding UTF8 $csv
Write-Host "Probe process ID: $PID"
[CursorProof]::Open($csv)
Write-Host "Saved: $csv"
