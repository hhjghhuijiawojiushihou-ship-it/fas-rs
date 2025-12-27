#[no_mangle]
pub extern fn AIBinder_getCallingUid() {}
#[no_mangle]
pub extern fn AIBinder_Weak_new() {}
#[no_mangle]
pub extern fn AIBinder_Weak_delete() {}
#[no_mangle]
pub extern fn AIBinder_Weak_promote() {}
#[no_mangle]
pub extern fn AIBinder_incStrong() {}
#[no_mangle]
pub extern fn AIBinder_Weak_clone() {}
#[no_mangle]
pub extern fn AIBinder_lt() {}
#[no_mangle]
pub extern fn AIBinder_Weak_lt() {}
#[no_mangle]
pub extern fn AIBinder_Class_define() {}
#[no_mangle]
pub extern fn AIBinder_Class_setOnDump() {}
#[no_mangle]
pub extern fn AIBinder_Class_disableInterfaceTokenHeader() {}
#[no_mangle]
pub extern fn AIBinder_Class_setHandleShellCommand() {}
#[no_mangle]
pub extern fn AIBinder_Class_getDescriptor() {}
#[no_mangle]
pub extern fn AIBinder_new() {}
#[no_mangle]
pub extern fn AIBinder_isRemote() {}
#[no_mangle]
pub extern fn AIBinder_isAlive() {}
#[no_mangle]
pub extern fn AIBinder_ping() {}
#[no_mangle]
pub extern fn AIBinder_dump() {}
#[no_mangle]
pub extern fn AIBinder_linkToDeath() {}
#[no_mangle]
pub extern fn AIBinder_unlinkToDeath() {}
#[no_mangle]
pub extern fn AIBinder_getCallingPid() {}
#[no_mangle]
pub extern fn AIBinder_isHandlingTransaction() {}
#[no_mangle]
pub extern fn AIBinder_decStrong() {}
#[no_mangle]
pub extern fn AIBinder_debugGetRefCount() {}
#[no_mangle]
pub extern fn AIBinder_associateClass() {}
#[no_mangle]
pub extern fn AIBinder_getClass() {}
#[no_mangle]
pub extern fn AIBinder_getUserData() {}
#[no_mangle]
pub extern fn AIBinder_prepareTransaction() {}
#[no_mangle]
pub extern fn AIBinder_transact() {}
#[no_mangle]
pub extern fn AIBinder_DeathRecipient_new() {}
#[no_mangle]
pub extern fn AIBinder_DeathRecipient_setOnUnlinked() {}
#[no_mangle]
pub extern fn AIBinder_DeathRecipient_delete() {}
#[no_mangle]
pub extern fn AIBinder_getExtension() {}
#[no_mangle]
pub extern fn AIBinder_setExtension() {}
#[no_mangle]
pub extern fn AIBinder_setRequestingSid() {}
#[no_mangle]
pub extern fn AIBinder_getCallingSid() {}
#[no_mangle]
pub extern fn AIBinder_setMinSchedulerPolicy() {}
#[no_mangle]
pub extern fn AIBinder_setInheritRt() {}
#[no_mangle]
pub extern fn AIBinder_fromJavaBinder() {}
#[no_mangle]
pub extern fn AIBinder_toJavaBinder() {}
#[no_mangle]
pub extern fn AParcel_delete() {}
#[no_mangle]
pub extern fn AParcel_setDataPosition() {}
#[no_mangle]
pub extern fn AParcel_getDataPosition() {}
#[no_mangle]
pub extern fn AParcel_markSensitive() {}
#[no_mangle]
pub extern fn AParcel_writeStrongBinder() {}
#[no_mangle]
pub extern fn AParcel_readStrongBinder() {}
#[no_mangle]
pub extern fn AParcel_writeParcelFileDescriptor() {}
#[no_mangle]
pub extern fn AParcel_readParcelFileDescriptor() {}
#[no_mangle]
pub extern fn AParcel_writeStatusHeader() {}
#[no_mangle]
pub extern fn AParcel_readStatusHeader() {}
#[no_mangle]
pub extern fn AParcel_writeString() {}
#[no_mangle]
pub extern fn AParcel_readString() {}
#[no_mangle]
pub extern fn AParcel_writeStringArray() {}
#[no_mangle]
pub extern fn AParcel_readStringArray() {}
#[no_mangle]
pub extern fn AParcel_writeParcelableArray() {}
#[no_mangle]
pub extern fn AParcel_readParcelableArray() {}
#[no_mangle]
pub extern fn AParcel_writeInt32() {}
#[no_mangle]
pub extern fn AParcel_writeUint32() {}
#[no_mangle]
pub extern fn AParcel_writeInt64() {}
#[no_mangle]
pub extern fn AParcel_writeUint64() {}
#[no_mangle]
pub extern fn AParcel_writeFloat() {}
#[no_mangle]
pub extern fn AParcel_writeDouble() {}
#[no_mangle]
pub extern fn AParcel_writeBool() {}
#[no_mangle]
pub extern fn AParcel_writeChar() {}
#[no_mangle]
pub extern fn AParcel_writeByte() {}
#[no_mangle]
pub extern fn AParcel_readInt32() {}
#[no_mangle]
pub extern fn AParcel_readUint32() {}
#[no_mangle]
pub extern fn AParcel_readInt64() {}
#[no_mangle]
pub extern fn AParcel_readUint64() {}
#[no_mangle]
pub extern fn AParcel_readFloat() {}
#[no_mangle]
pub extern fn AParcel_readDouble() {}
#[no_mangle]
pub extern fn AParcel_readBool() {}
#[no_mangle]
pub extern fn AParcel_readChar() {}
#[no_mangle]
pub extern fn AParcel_readByte() {}
#[no_mangle]
pub extern fn AParcel_writeInt32Array() {}
#[no_mangle]
pub extern fn AParcel_writeUint32Array() {}
#[no_mangle]
pub extern fn AParcel_writeInt64Array() {}
#[no_mangle]
pub extern fn AParcel_writeUint64Array() {}
#[no_mangle]
pub extern fn AParcel_writeFloatArray() {}
#[no_mangle]
pub extern fn AParcel_writeDoubleArray() {}
#[no_mangle]
pub extern fn AParcel_writeBoolArray() {}
#[no_mangle]
pub extern fn AParcel_writeCharArray() {}
#[no_mangle]
pub extern fn AParcel_writeByteArray() {}
#[no_mangle]
pub extern fn AParcel_readInt32Array() {}
#[no_mangle]
pub extern fn AParcel_readUint32Array() {}
#[no_mangle]
pub extern fn AParcel_readInt64Array() {}
#[no_mangle]
pub extern fn AParcel_readUint64Array() {}
#[no_mangle]
pub extern fn AParcel_readFloatArray() {}
#[no_mangle]
pub extern fn AParcel_readDoubleArray() {}
#[no_mangle]
pub extern fn AParcel_readBoolArray() {}
#[no_mangle]
pub extern fn AParcel_readCharArray() {}
#[no_mangle]
pub extern fn AParcel_readByteArray() {}
#[no_mangle]
pub extern fn AParcel_getAllowFds() {}
#[no_mangle]
pub extern fn AParcel_reset() {}
#[no_mangle]
pub extern fn AParcel_getDataSize() {}
#[no_mangle]
pub extern fn AParcel_appendFrom() {}
#[no_mangle]
pub extern fn AParcel_create() {}
#[no_mangle]
pub extern fn AParcel_marshal() {}
#[no_mangle]
pub extern fn AParcel_unmarshal() {}
#[no_mangle]
pub extern fn AParcel_fromJavaParcel() {}
#[no_mangle]
pub extern fn ABinderProcess_startThreadPool() {}
#[no_mangle]
pub extern fn ABinderProcess_setThreadPoolMaxThreadCount() {}
#[no_mangle]
pub extern fn ABinderProcess_isThreadPoolStarted() {}
#[no_mangle]
pub extern fn ABinderProcess_joinThreadPool() {}
#[no_mangle]
pub extern fn ABinderProcess_setupPolling() {}
#[no_mangle]
pub extern fn ABinderProcess_handlePolledCommands() {}
#[no_mangle]
pub extern fn AIBinder_markVendorStability() {}
#[no_mangle]
pub extern fn AIBinder_markSystemStability() {}
#[no_mangle]
pub extern fn AIBinder_markVintfStability() {}
#[no_mangle]
pub extern fn AIBinder_forceDowngradeToVendorStability() {}
#[no_mangle]
pub extern fn AIBinder_forceDowngradeToSystemStability() {}
#[no_mangle]
pub extern fn AStatus_newOk() {}
#[no_mangle]
pub extern fn AStatus_fromExceptionCode() {}
#[no_mangle]
pub extern fn AStatus_fromExceptionCodeWithMessage() {}
#[no_mangle]
pub extern fn AStatus_fromServiceSpecificError() {}
#[no_mangle]
pub extern fn AStatus_fromServiceSpecificErrorWithMessage() {}
#[no_mangle]
pub extern fn AStatus_fromStatus() {}
#[no_mangle]
pub extern fn AStatus_isOk() {}
#[no_mangle]
pub extern fn AStatus_getExceptionCode() {}
#[no_mangle]
pub extern fn AStatus_getServiceSpecificError() {}
#[no_mangle]
pub extern fn AStatus_getStatus() {}
#[no_mangle]
pub extern fn AStatus_getMessage() {}
#[no_mangle]
pub extern fn AStatus_getDescription() {}
#[no_mangle]
pub extern fn AStatus_deleteDescription() {}
#[no_mangle]
pub extern fn AStatus_delete() {}
#[no_mangle]
pub extern fn AServiceManager_addService() {}
#[no_mangle]
pub extern fn AServiceManager_checkService() {}
#[no_mangle]
pub extern fn AServiceManager_getService() {}
#[no_mangle]
pub extern fn AServiceManager_registerLazyService() {}
#[no_mangle]
pub extern fn AServiceManager_waitForService() {}
#[no_mangle]
pub extern fn AServiceManager_registerForServiceNotifications() {}
#[no_mangle]
pub extern fn AServiceManager_NotificationRegistration_delete() {}
#[no_mangle]
pub extern fn AServiceManager_isDeclared() {}
#[no_mangle]
pub extern fn AServiceManager_forEachDeclaredInstance() {}
#[no_mangle]
pub extern fn AServiceManager_isUpdatableViaApex() {}
#[no_mangle]
pub extern fn AServiceManager_getUpdatableApexName() {}
#[no_mangle]
pub extern fn AServiceManager_forceLazyServicesPersist() {}
#[no_mangle]
pub extern fn AServiceManager_setActiveServicesCallback() {}
#[no_mangle]
pub extern fn AServiceManager_tryUnregister() {}
#[no_mangle]
pub extern fn AServiceManager_reRegister() {}
#[no_mangle]
pub extern fn _Z25AIBinder_toPlatformBinderP8AIBinder() {}
#[no_mangle]
pub extern fn _Z27AIBinder_fromPlatformBinderRKN7android2spINS_7IBinderEEE() {}
#[no_mangle]
pub extern fn _Z26AParcel_viewPlatformParcelP7AParcel() {}
#[no_mangle]
pub extern fn _Z26AParcel_viewPlatformParcelPK7AParcel() {}
