#include <sys/stat.h>
#include <sys/types.h>
#include <sys/fcntl.h>
#include <sys/times.h>
#include <sys/errno.h>
#include <sys/time.h>
#include <stdio.h>
#include <errno.h>
#undef errno
extern int errno;

void _exit(int status) {
    asm volatile (
        "mov x8, #3\n"
        "svc #0\n"
        :
        :
        : "x8"
    );

    while (1);
};

int _close(int file) {
    return -1;
}

char *__env[1] = { 0 };
char **environ = __env;

int _execve(char *name, char **argv, char **env) {
    errno = ENOMEM;
    return -1;
}

int _fork() {
    errno = EAGAIN;
    return -1;
}

int _fstat(int file, struct stat *st) {
    st->st_mode = S_IFCHR;
    return 0;
}

int _getpid() {
    int pid;

    asm volatile (
        "mov x8, #4\n"
        "svc #0\n"
        "mov %0, x0\n"
        : "=r" (pid)
        :
        : "x8", "x0"
    );

    return pid;
}

int _isatty(int file) {
    return 1;
}

int _kill(int pid, int sig) {
    errno = EINVAL;
    return -1;
}

int _link(char *old, char *new) {
    errno = EMLINK;
    return -1;
}

int _lseek(int file, int ptr, int dir) {
    return 0;
}

int _open(const char *name, int flags, ...) {
    return -1;
}

int _read(int file, char *ptr, int len) {
    return 0;
}

// COME BACK AND IMPLEMENT PROPERLY SOON.
caddr_t _sbrk(int incr) {
    extern char _end;		/* Defined by the linker */
    static char *heap_end;
    char *prev_heap_end;
 
    if (heap_end == 0) {
        heap_end = &_end;
    }
    prev_heap_end = heap_end;

    heap_end += incr;
    return (caddr_t) prev_heap_end;
}


int _stat(const char *file, struct stat *st) {
    st->st_mode = S_IFCHR;
    return 0;
}

clock_t _times(struct tms *buf) {
    return -1;
}

int _unlink(char *name) {
    errno = ECHILD;
    return -1;
}

int _wait(int *status) {
    errno = ECHILD;
    return -1;
}

int _write(int file, char *ptr, int len) {
    int ret;

    asm volatile (
        "mov x0, %1\n"
        "mov x1, %2\n"
        "mov x2, %3\n"
        "mov x8, #1\n"
        "svc #0\n"
        "mov %0, x0\n"
        : "=r" (ret)
        : "r" (file), "r" (ptr), "r" (len)
        : "x0", "x1", "x2", "x8", "memory"
    );

    return ret;
}


int _gettimeofday(struct timeval *p, void *z) {
    return -1;
}