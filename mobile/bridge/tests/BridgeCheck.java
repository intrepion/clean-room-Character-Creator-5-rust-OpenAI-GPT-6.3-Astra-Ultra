package studio.sitterlight;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.charset.StandardCharsets;

final class Bridge {
    static native byte[] requestV1(byte[] project,byte[] message);
}

public class BridgeCheck {
    public static void main(String[] args) throws Exception {
        System.loadLibrary("sitterlight");
        byte[] project=Files.readAllBytes(Path.of(args[0]));
        byte[] view=Bridge.requestV1(project,"{\"op\":\"view\"}".getBytes(StandardCharsets.UTF_8));
        assert view[0]==0;
        assert new String(view,StandardCharsets.UTF_8).contains("500b9782582dd9fa7e39bde664f463166676df8f27315ca485571d9379dce87e");
        assert Bridge.requestV1(project,new byte[4100])[0]==1;
        long start=System.nanoTime();
        byte[] pixels=Bridge.requestV1(project,"{\"op\":\"render\",\"width\":512,\"height\":512}".getBytes(StandardCharsets.UTF_8));
        assert pixels[0]==0 : new String(pixels,StandardCharsets.UTF_8);
        assert pixels.length==512*512*4+1;
        System.out.printf("JNI received %d RGBA bytes in %.2f ms (includes device setup)%n",pixels.length-1,(System.nanoTime()-start)/1e6);
    }
}
