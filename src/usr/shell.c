#include <unistd.h>

int main(int argc, char* argv[]) {
    write(STDOUT_FILENO, "Bakhshov", 9);

    return 0;
}