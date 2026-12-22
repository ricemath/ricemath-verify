import com.ricemath.verify.Verify;
import com.ricemath.verify.VerifyException;

public class Example {
    public static void main(String[] args) {
        System.out.println("absolute error: " + Verify.absError(1.0, 1.5));
        System.out.println("ULP steps: " + Verify.ulpDistance(1.0, Math.nextUp(1.0)).orElseThrow());
        try {
            Verify.relError(0.0, 1.0);
        } catch (VerifyException error) {
            System.out.println(error.kind() + ": " + error.field());
        }
    }
}
