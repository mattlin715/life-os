import yaml,subprocess
from pathlib import Path
data=yaml.load(Path('.github/workflows/windows-canonical-cloud.yml').read_text(),Loader=yaml.BaseLoader)
assert data['on']=={'push':{'branches':['codex/windows-canonical-cloud-verification'],'paths':['windows-cloud/attempt.txt']}}
assert data['permissions']=={'contents':'read'}
job,=data['jobs'].values()
assert job['runs-on']=='windows-2022' and job['timeout-minutes']=='75'
assert 'github.event.repository.private == false' in job['if'] and "github.repository_id == '1289862714'" in job['if']
step,=job['steps']
assert 'uses' not in step and 'secrets.' not in str(data)
subprocess.run(['powershell','-NoProfile','-Command','$e=$null;$null=[System.Management.Automation.Language.Parser]::ParseInput([Console]::In.ReadToEnd(),[ref]$null,[ref]$e);if($e.Count){$e;exit 1}'],input=step['run'].encode(),check=True)
print('YAML branch/event, public visibility, repo ID, least privilege, standard runner, timeout, no external actions, PowerShell parse OK')
