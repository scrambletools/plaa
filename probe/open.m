#import <Foundation/Foundation.h>
#import <AudioVideoBridging/AudioVideoBridging.h>
#import <IOKit/IOKitLib.h>
#import <sys/wait.h>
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
  const char *n[] = {"IOSurfaceRootUserClient", "IOAVBValidateUserClient", "IOAVB17221ACMPServiceUserClient", "IOAVB17221AECPServiceUserClient", "IOAVB17221EntityDiscoveryUserClient", "IOAVBNubUserClient", "IOTimeSyncClockManagerUserClient"};
  for (int i = 0; i < 7; i++) {
    printf("%s allowed by filters:", n[i]);
    for (int f = 1; f < 160; f++) {
      pid_t parent = getpid(), p = fork();
      if (!p) _exit(sandbox_check(parent, "iokit-open-user-client", f, n[i]) == 0 ? 7 : 0);
      int st = 0; waitpid(p, &st, 0);
      if (WIFSIGNALED(st)) printf(" %d!", f); else if (WEXITSTATUS(st) == 7) printf(" %d", f);
    }
    printf("\n");
  }
} return 0; }
