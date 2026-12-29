#include <errno.h>
#include <fcntl.h>
#include <net/bpf.h>
#include <net/if.h>
#include <poll.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>
#define SAY(what, ok) do { errno = 0; int y = (ok); printf("%s: %s\n", what, y ? "ok" : strerror(errno)); } while (0)
static int take(int s) {
    char byte; struct iovec io = {&byte, 1};
    union { char b[CMSG_SPACE(sizeof(int))]; struct cmsghdr a; } u;
    struct msghdr m = {.msg_iov = &io, .msg_iovlen = 1, .msg_control = u.b, .msg_controllen = sizeof u.b};
    if (recvmsg(s, &m, 0) <= 0) { perror("recvmsg"); return -1; }
    struct cmsghdr *c = CMSG_FIRSTHDR(&m);
    if (!c) { puts("no descriptor came"); return -1; }
    int fd; memcpy(&fd, CMSG_DATA(c), sizeof fd); return fd;
}
static void use(int fd, const char *name) {
    u_int len = 65536, on = 1; SAY("BIOCSBLEN", ioctl(fd, BIOCSBLEN, &len) == 0);
    struct ifreq r = {0}; strlcpy(r.ifr_name, name, sizeof r.ifr_name);
    SAY("BIOCSETIF", ioctl(fd, BIOCSETIF, &r) == 0);
    SAY("BIOCIMMEDIATE", ioctl(fd, BIOCIMMEDIATE, &on) == 0);
    SAY("BIOCSHDRCMPLT", ioctl(fd, BIOCSHDRCMPLT, &on) == 0);
    SAY("BIOCPROMISC", ioctl(fd, BIOCPROMISC) == 0);
    struct bpf_insn all = BPF_STMT(BPF_RET + BPF_K, (u_int)-1); struct bpf_program p = {1, &all};
    SAY("BIOCSETF", ioctl(fd, BIOCSETF, &p) == 0);
    unsigned char frame[60] = {0x91, 0xe0, 0xf0, 0, 0xff, 0, 2, 0, 0, 0, 0, 1, 0x22, 0xf0};
    SAY("write a frame", write(fd, frame, sizeof frame) == sizeof frame);
    struct pollfd w = {fd, POLLIN, 0}; int n = poll(&w, 1, 5000);
    char *b = malloc(len); ssize_t got = n > 0 ? read(fd, b, len) : -1;
    printf("read frames: %zd bytes %s\n", got, got < 0 ? strerror(errno) : "");
}
int main(int c, char **v) {
    setvbuf(stdout, 0, _IONBF, 0);
    printf("HOME %s\nTMPDIR %s\n", getenv("HOME"), getenv("TMPDIR"));
    SAY("open /dev/bpf0 itself", open("/dev/bpf0", O_RDWR) >= 0);
    int m = socket(AF_INET, SOCK_DGRAM, 0);
    struct ifreq r = {0}; strlcpy(r.ifr_name, v[1], sizeof r.ifr_name);
    r.ifr_addr.sa_family = AF_UNSPEC; r.ifr_addr.sa_len = 16;
    unsigned char g[6] = {0x91, 0xe0, 0xf0, 1, 0, 0}; memcpy(r.ifr_addr.sa_data, g, 6);
    SAY("SIOCADDMULTI", ioctl(m, SIOCADDMULTI, &r) == 0);
    for (int i = 2; i < c; i++) {
        struct sockaddr_un a = {.sun_family = AF_UNIX}; strlcpy(a.sun_path, v[i], sizeof a.sun_path);
        int s = socket(AF_UNIX, SOCK_STREAM, 0);
        printf("\n-- connect to %s\n", v[i]);
        int ok = connect(s, (void *)&a, sizeof a) == 0;
        printf("connect: %s\n", ok ? "ok" : strerror(errno));
        if (ok) { int fd = take(s); if (fd >= 0) use(fd, v[1]); }
    }
    puts("\n-- listen in the container");
    struct sockaddr_un a = {.sun_family = AF_UNIX};
    const char *t = getenv("TMPDIR"); size_t n = strlen(t);
    snprintf(a.sun_path, sizeof a.sun_path, "%s%sbpf.sock", t, n && t[n - 1] == '/' ? "" : "/"); unlink(a.sun_path);
    int l = socket(AF_UNIX, SOCK_STREAM, 0); SAY("bind", bind(l, (void *)&a, sizeof a) == 0); listen(l, 1);
    printf("LISTEN %s\n", a.sun_path);
    struct pollfd w = {l, POLLIN, 0};
    if (poll(&w, 1, 15000) > 0) { int s = accept(l, 0, 0); int fd = take(s); if (fd >= 0) use(fd, v[1]); }
    else puts("the helper did not come");
}
