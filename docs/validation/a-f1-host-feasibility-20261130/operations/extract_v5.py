"""One-time bounded extraction; refuses any pre-existing source difference."""
from pathlib import Path
import hashlib, json, subprocess, textwrap

repo=Path('/workspace/r3-governance-source')
path=repo/'src-tauri/src/schema_v5_experience_write.rs'
old=path.read_text()
base=subprocess.check_output(['git','show','0e8e464c2a6057ec557f315571f3e9e0c80f550f:src-tauri/src/schema_v5_experience_write.rs'],cwd=repo).decode()
assert old==base
start=old.index('async fn apply_command(')
end=old.index('\nasync fn verify_experience_database(',start)
command=old[start:end]
markers=[
    '        ExperienceWriteCommand::Create(input) => {\n',
    '        ExperienceWriteCommand::Update {\n',
    '        ExperienceWriteCommand::Delete {\n',
    '        ExperienceWriteCommand::Import(inputs) => {\n',
]
positions=[command.index(m) for m in markers]
arms=[command[positions[i]:positions[i+1]] for i in range(3)]
bodies=[arms[0][len(markers[0]):-len('        }\n')],
        arms[1][arms[1].index('        } => {\n')+len('        } => {\n'):-len('        }\n')],
        arms[2][arms[2].index('        } => {\n')+len('        } => {\n'):-len('        }\n')]]
proof={}
functions=[]
for name,args,body in zip(['create','update','delete'],[
    'input: &ExperienceWriteInput,',
    'id: &String,\n    expected_revision_id: &String,\n    content: &String,\n    updated_at: &String,',
    'id: &String,\n    expected_revision_id: &String,',
],bodies):
    extracted=textwrap.indent(textwrap.dedent(body),'    ')
    assert textwrap.dedent(extracted)==textwrap.dedent(body)
    proof[name]={'original_body_sha256':hashlib.sha256(textwrap.dedent(body).encode()).hexdigest(),
                 'extracted_body_sha256':hashlib.sha256(textwrap.dedent(extracted).encode()).hexdigest(),
                 'only_indentation_changed':True}
    functions.append(f'''async fn apply_{name}_core(
    transaction: &mut CoreTransaction<'_>,
    {args}
    context: &ExperienceWriteContext<'_>,
) -> Result<ExperienceWriteOutcome, MigrationError> {{
    let connection = &mut *transaction.connection;
{extracted}}}
''')
capability='''// A connection-local borrow, constructed only after the caller's complete
// positive gate and guard setup. It cannot open a database or commit a write.
// Keep this type and its fields private: IPC/path writers cannot manufacture it.
struct CoreTransaction<'a> {
    connection: &'a mut SqliteConnection,
}

impl<'a> CoreTransaction<'a> {
    async fn verified_v5(
        connection: &'a mut SqliteConnection,
        origin: ExperienceOriginContract,
        context: &ExperienceWriteContext<'_>,
    ) -> Result<Self, MigrationError> {
        verify_experience_database(connection, origin).await?;
        raw_sql("PRAGMA defer_foreign_keys = ON")
            .execute(&mut *connection)
            .await
            .map_err(|error| migration_error("experience_write_deferred_fk_failed", error))?;
        insert_guard(connection, context).await?;
        Ok(Self { connection })
    }
}

'''
new_command='''async fn apply_command(
    transaction: &mut CoreTransaction<'_>,
    command: &ExperienceWriteCommand,
    context: &ExperienceWriteContext<'_>,
) -> Result<ExperienceWriteOutcome, MigrationError> {
    match command {
        ExperienceWriteCommand::Create(input) => {
            apply_create_core(transaction, input, context).await
        }
        ExperienceWriteCommand::Update { id, expected_revision_id, content, updated_at } => {
            apply_update_core(transaction, id, expected_revision_id, content, updated_at, context).await
        }
        ExperienceWriteCommand::Delete { id, expected_revision_id } => {
            apply_delete_core(transaction, id, expected_revision_id, context).await
        }
'''+command[positions[3]:]
# The import arm stays byte-identical; only introduce its existing connection borrow.
new_command=new_command.replace(markers[3],markers[3]+'            let connection = &mut *transaction.connection;\n',1)
new=old[:start]+capability+'\n'.join(functions)+'\n'+new_command+old[end:]
gate='''    verify_experience_database(connection, origin).await?;
    raw_sql("PRAGMA defer_foreign_keys = ON")
        .execute(&mut *connection)
        .await
        .map_err(|error| migration_error("experience_write_deferred_fk_failed", error))?;
    insert_guard(connection, context).await?;
    let mut outcome = apply_command(connection, command, context).await?;'''
replacement='''    let mut transaction = CoreTransaction::verified_v5(connection, origin, context).await?;
    let mut outcome = apply_command(&mut transaction, command, context).await?;
    drop(transaction);'''
assert new.count(gate)==1
new=new.replace(gate,replacement)
path.write_text(new)
proof['source_base']='0e8e464c2a6057ec557f315571f3e9e0c80f550f'
proof['original_source_sha256']=hashlib.sha256(old.encode()).hexdigest()
proof['extracted_source_sha256']=hashlib.sha256(new.encode()).hexdigest()
proof['import_body_unchanged']=command[positions[3]+len(markers[3]):] in new
Path(__file__).with_name('V5_EXTRACTION_STRUCTURE.json').write_text(json.dumps(proof,indent=2)+'\n')
print(json.dumps(proof,indent=2))
