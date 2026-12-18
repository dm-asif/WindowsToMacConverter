// Original, freestanding Win32 smoke test. No Microsoft runtime is linked.
#define API __declspec(dllimport) __stdcall
__declspec(dllimport) void __stdcall ExitProcess(unsigned);
#ifdef GUI
__declspec(dllimport) int __stdcall MessageBoxA(void *, const char *, const char *, unsigned);
#else
__declspec(dllimport) void *__stdcall GetStdHandle(unsigned);
__declspec(dllimport) int __stdcall WriteFile(void *,const char *,unsigned,unsigned *,void *);
#endif
void entry(void) {
#ifdef GUI
    ExitProcess(MessageBoxA(0,"The Windows dialog is working.","Converter test",0)==1 ? 0 : 1);
#else
    const char msg[]="CONVERTER_HELLO_OK\r\n";
    unsigned written=0;
    int ok=WriteFile(GetStdHandle((unsigned)-11),msg,sizeof(msg)-1,&written,0);
    ExitProcess(ok && written==sizeof(msg)-1 ? 0 : 1);
#endif
}
