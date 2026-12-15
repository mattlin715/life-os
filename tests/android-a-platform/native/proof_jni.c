#include <jni.h>
#include <stdlib.h>
#include <stdint.h>
extern void lifeos_proof_set_launcher(int (*callback)(const char *));
extern char *lifeos_proof_run(const char *,const char *);
extern void lifeos_proof_free(char *);
static JavaVM *vm;
static jclass bridge;
static int launch(const char *request){
    JNIEnv *env=0;int attached=0;
    if((*vm)->GetEnv(vm,(void**)&env,JNI_VERSION_1_6)!=JNI_OK){
        if((*vm)->AttachCurrentThread(vm,&env,0)!=JNI_OK)return 10;attached=1;
    }
    jmethodID method=(*env)->GetStaticMethodID(env,bridge,"spawn","(Ljava/lang/String;)I");
    if(!method)return 11;
    jstring text=(*env)->NewStringUTF(env,request);int result=(*env)->CallStaticIntMethod(env,bridge,method,text);(*env)->DeleteLocalRef(env,text);
    if((*env)->ExceptionCheck(env)){(*env)->ExceptionDescribe(env);(*env)->ExceptionClear(env);result=12;}
    if(attached)(*vm)->DetachCurrentThread(vm);
    return result;
}
JNIEXPORT jint JNI_OnLoad(JavaVM *machine,void *reserved){vm=machine;return JNI_VERSION_1_6;}
JNIEXPORT jstring JNICALL Java_com_lifeos_review_v15_a_b1b2_NativeBridge_nativeRun(JNIEnv *env,jclass cls,jstring base,jstring request){
    if(!bridge)bridge=(*env)->NewGlobalRef(env,cls);
    lifeos_proof_set_launcher(launch);
    const char *b=(*env)->GetStringUTFChars(env,base,0),*r=(*env)->GetStringUTFChars(env,request,0);
    char *reply=lifeos_proof_run(b,r);jstring result=(*env)->NewStringUTF(env,reply);lifeos_proof_free(reply);
    (*env)->ReleaseStringUTFChars(env,base,b);(*env)->ReleaseStringUTFChars(env,request,r);return result;
}
