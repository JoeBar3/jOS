#include <unistd.h>
#include <stdlib.h>

void yield() {
    asm volatile (
        "mov x8, #7\n"
        "svc #0\n"
        : 
        : 
        : "memory"
    );
}

int main(int argc, char* argv[]) {
    write(STDOUT_FILENO, "Welcome to the demo program!\nPlease enter a number: ", 53);

    char* num = malloc(3 * sizeof(char));
    if (num == NULL) {
        write(STDOUT_FILENO, "Problem with malloc\n", 21);
        return 0;
    }

    read(STDIN_FILENO, num, 1);
    num[1] = '\n';
    num[2] = 0;

    write(STDOUT_FILENO, num, 3);

    int num_iterations = ( *num) - '0';

    int pid = fork();
    if (pid == 0) {
        write(STDOUT_FILENO, "Hello I am the forked process!\n", 32);

        for (int i = 0; i < num_iterations; i++) {
            write(STDOUT_FILENO, "Forked iteration.\n", 19);
            yield();
        }

        write(STDOUT_FILENO, "Forked done!\n", 14);
        yield();
        while (1);
    } else {
        write(STDOUT_FILENO, "Hello I am the original process!\n", 34);

        for (int i = 0; i < num_iterations; i++) {
            write(STDOUT_FILENO, "Original iteration.\n", 21);
            yield();
        }

        write(STDOUT_FILENO, "Original done!\n", 16);
        yield();
        while (1);
    }

    return 0;
}