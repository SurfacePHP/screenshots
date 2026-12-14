#import "SurfaceApplePlugin.h"

SURFACE_APPLE_PLUGIN(screenshots, ^(NSString *op, NSDictionary *args, SurfaceCompletion done) {
    if ([op isEqualToString:@"isProtected"]) { done(@NO, nil); return; }
    if (![op isEqualToString:@"capture"]) {
        done(nil, @"iOS cannot block still screenshots; use SystemWindow::privacyShield for recording"); return;
    }
    UIWindow *window = surface_apple_presenter().view.window;
    if (!window || CGRectIsEmpty(window.bounds)) { done(nil, @"No active application window"); return; }
    UIGraphicsImageRenderer *renderer = [[UIGraphicsImageRenderer alloc] initWithBounds:window.bounds];
    __block BOOL drawn = NO;
    UIImage *image = [renderer imageWithActions:^(UIGraphicsImageRendererContext *context) {
        drawn = [window drawViewHierarchyInRect:window.bounds afterScreenUpdates:YES];
    }];
    if (!drawn) { done(nil, @"Window capture failed"); return; }
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
        NSString *path = [NSTemporaryDirectory() stringByAppendingPathComponent:
            [NSUUID.UUID.UUIDString stringByAppendingPathExtension:@"png"]];
        NSError *error = nil;
        if ([UIImagePNGRepresentation(image) writeToFile:path options:NSDataWritingAtomic error:&error])
            done(path, nil);
        else done(nil, error.localizedDescription ?: @"Cannot save capture");
    });
})
