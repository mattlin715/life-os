import os,sys
from pathlib import Path
env=os.environ.copy()
for k in ['DOCKER_HOST','DOCKER_CONTEXT','DOCKER_TLS','DOCKER_TLS_VERIFY','DOCKER_CERT_PATH']:env.pop(k,None)
os.execvpe('docker',['docker','--host=unix:///var/run/docker.sock',*sys.argv[1:]],env)
