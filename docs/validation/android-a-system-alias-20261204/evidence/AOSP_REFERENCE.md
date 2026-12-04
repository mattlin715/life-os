Primary reference (fixed revision): https://android.googlesource.com/platform/system/core/+/e994c06f583582fba26643d89ca3099a11498e7c/rootdir/init.rc
Relevant directives (15 source words total):
mkdir /data/data 0771 system system
mkdir /data/user 0711 system system
symlink /data/data /data/user/0
This establishes Android's known OS alias pattern; it does not establish this Zenfone's current target/permissions. Those are checked by the candidate before any storage action. Android-15 tag URL open was unavailable via web tool; no claim of current device OS version from this older fixed primary source.
