cd usr
make clean
make
cd ..
rm -rf ramfs
mkdir -p ramfs/bin

for file in usr/*.bin; do
    filename=$(basename "$file")
    
    name_no_ext="${filename%.bin}"
    
    cp "$file" "ramfs/bin/$name_no_ext"
done

cp usr/shell ramfs/bin/
tar -cvf ramfs.tar --format=ustar -C ramfs .