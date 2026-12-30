#import <Foundation/Foundation.h>
#import <AudioVideoBridging/AudioVideoBridging.h>
#import <IOKit/IOKitLib.h>
int main(int c, char **v) { @autoreleasepool {
  setvbuf(stdout, 0, _IONBF, 0);
  printf("container: %s, framework: %d\n", getenv("APP_SANDBOX_CONTAINER_ID") ?: "none", NSClassFromString(@"AVBInterface") != nil);
  for (int i = 1; i < c; i++) {
    io_service_t s = IOServiceGetMatchingService(0, IOServiceMatching(v[i]));
    if (!s) { printf("%s: no such service here\n", v[i]); continue; }
    for (uint32_t t = 0; t < 3; t++) {
      io_connect_t o = 0; kern_return_t r = IOServiceOpen(s, mach_task_self(), t, &o);
      printf("%s type %u: %#x %s\n", v[i], t, r, mach_error_string(r));
      if (o) IOServiceClose(o);
    }
    IOObjectRelease(s);
  }
} return 0; }
