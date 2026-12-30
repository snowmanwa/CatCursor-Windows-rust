// Direct synthetic draw-sink readback against pinned v1.8.2 production RigRenderer.
#include "rig_renderer.h"
#include <fstream>
#include <iostream>
int main(int argc,char** argv){
 if(argc!=3)return 2;
 DrawSink sink;
 std::ifstream input(argv[1]); double v;
 while(input>>v)sink.buf.push_back(v);
 if(!input.eof()||sink.buf.empty())return 3;
 RigRenderer renderer;
 if(!renderer.init(256,256))return 4;
 renderer.render(sink);
 std::ofstream out(argv[2],std::ios::binary);
 out.write(static_cast<const char*>(renderer.bits),256*256*4);
 if(!out)return 5;
 std::cout<<"C++ pinned SOFTWARE direct native readback 262144 bytes"<<std::endl;
 return 0;
}
