#import <Foundation/Foundation.h>
#include <dlfcn.h>
#include <mach-o/dyld.h>
#include <mach-o/getsect.h>
int main(int c, char **v) {
  for (int a = 1; a < c; a++) {
    printf("-- %s: %s\n", v[a], dlopen(v[a], RTLD_NOW) ? "loaded" : dlerror());
    for (uint32_t i = 0; i < _dyld_image_count(); i++) {
      if (!strstr(_dyld_get_image_name(i), strrchr(v[a], '/'))) continue;
      unsigned long n = 0;
      const char *p = (void *)getsectiondata((void *)_dyld_get_image_header(i), "__TEXT", "__cstring", &n), *e = p + n;
      for (; p && p < e; p += strlen(p) + 1) if (strlen(p) > 3) puts(p);
    }
  }
}
