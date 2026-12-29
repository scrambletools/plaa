#include <fcntl.h>
#include <net/bpf.h>
#include <net/if.h>
#include <sys/ioctl.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/un.h>
#include <unistd.h>
static const char *name;
static void give(int s) {
    int fd = -1; char p[32];
    for (int i = 0; i < 99 && fd < 0; i++) { snprintf(p, sizeof p, "/dev/bpf%d", i); fd = open(p, O_RDWR); }
    u_int len = 65536, on = 1; struct ifreq r = {0}; strlcpy(r.ifr_name, name, sizeof r.ifr_name);
    struct bpf_insn all = BPF_STMT(BPF_RET + BPF_K, (u_int)-1); struct bpf_program p2 = {1, &all};
    if (ioctl(fd, BIOCSBLEN, &len) || ioctl(fd, BIOCSETIF, &r) || ioctl(fd, BIOCIMMEDIATE, &on) ||
        ioctl(fd, BIOCSHDRCMPLT, &on) || ioctl(fd, BIOCPROMISC) || ioctl(fd, BIOCSETF, &p2)) perror("helper set up");
    char byte = 1; struct iovec io = {&byte, 1};
    union { char b[CMSG_SPACE(sizeof(int))]; struct cmsghdr a; } u = {0};
    struct msghdr m = {.msg_iov = &io, .msg_iovlen = 1, .msg_control = u.b, .msg_controllen = sizeof u.b};
    struct cmsghdr *c = CMSG_FIRSTHDR(&m); c->cmsg_level = SOL_SOCKET; c->cmsg_type = SCM_RIGHTS;
    c->cmsg_len = CMSG_LEN(sizeof fd); memcpy(CMSG_DATA(c), &fd, sizeof fd);
    if (sendmsg(s, &m, 0) < 0) perror("sendmsg");
    close(fd); sleep(1);
}
int main(int c, char **v) {
    name = v[3];
    struct sockaddr_un a = {.sun_family = AF_UNIX}; strlcpy(a.sun_path, v[2], sizeof a.sun_path);
    int s = socket(AF_UNIX, SOCK_STREAM, 0);
    if (!strcmp(v[1], "to")) {
        if (connect(s, (void *)&a, sizeof a)) { perror("helper connect"); return 1; }
        puts("helper connected"); give(s); return 0;
    }
    if (bind(s, (void *)&a, sizeof a)) { perror("helper bind"); return 1; }
    chmod(v[2], 0666); listen(s, 4);
    for (;;) { int n = accept(s, 0, 0); give(n); close(n); }
}
