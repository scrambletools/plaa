#import <Foundation/Foundation.h>
#import <AudioVideoBridging/AudioVideoBridging.h>
#import <IOKit/IOKitLib.h>
int sandbox_check(pid_t, const char *, int, ...);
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
  const char *n[] = {"IOAVB17221ACMPServiceUserClient", "IOAVB17221AECPServiceUserClient", "IOAVB17221EntityDiscoveryUserClient", "IOAVB1722ApplicationControlServiceUserClient", "IOAVBNubUserClient", "IOTimeSyncClockManagerUserClient", "IOAVBValidateUserClient"};
  for (int i = 0; i < 7; i++) {
    printf("%s allowed by filters:", n[i]);
    for (int f = 1; f < 80; f++) if (sandbox_check(getpid(), "iokit-open-user-client", f, n[i]) == 0) printf(" %d", f);
    printf("\n");
  }
} return 0; }
