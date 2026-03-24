#include <unistd.h>

int main(int argc, char* argv[]) {
    write(STDOUT_FILENO, "Bakhshov\n", 9);

    return 0;
}