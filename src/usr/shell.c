#include <unistd.h>
#include <stdlib.h>

int main(int argc, char* argv[]) {
    //write(STDOUT_FILENO, "Bakhshov\n", 10);
    char* bakhshov_buffer = malloc(9 * sizeof(char));
    write(STDOUT_FILENO, "Malloc Call\n", 13);
    if (bakhshov_buffer == NULL) {
        write(STDOUT_FILENO, "No Bakhsov buffer\n", 19);
        return 1;
    }

    bakhshov_buffer[0] = 'B';
    bakhshov_buffer[1] = 'a';
    bakhshov_buffer[2] = 'k';
    bakhshov_buffer[3] = 'h';
    bakhshov_buffer[4] = 's';
    bakhshov_buffer[5] = 'h';
    bakhshov_buffer[6] = 'o';
    bakhshov_buffer[7] = 'v';
    bakhshov_buffer[8] = '\n';
    bakhshov_buffer[9] = 0;
    

    write(STDOUT_FILENO, bakhshov_buffer, 10);

    return 0;
}