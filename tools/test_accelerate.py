"""CPU-only tests of the optional OpenCL fallback and watchdog."""
import os
import subprocess
import unittest
from unittest.mock import patch
import accelerate


class AcceleratorTests(unittest.TestCase):
    def test_cuda_dispatch(self):
        with patch("accelerate.gpu_request",return_value=[[6]]) as worker:
            self.assertEqual(accelerate.product([[2]],[[3]],"cuda",5),[[6]])
            worker.assert_called_once_with([[2]],[[3]],5,worker="_cuda")
        with self.assertRaises(ValueError):
            accelerate.cuda_product([[1]],[[2]],[1,2])

    @unittest.skipUnless(os.getenv("NEXA_TEST_CUDA")=="1", "requires CUDA and CuPy")
    def test_cuda_relu(self):
        self.assertEqual(accelerate.gpu_request([[3],[-1]],[[2]],30,[1],worker="_cuda"),[[7],[0]])

    @unittest.skipUnless(os.getenv("NEXA_TEST_OPENCL")=="1", "requires OpenCL GPU")
    def test_vector_tail(self):
        a=[[2,3],[-1,8]]
        for n in (1,4,7,8,9):
            b=[list(range(n)),list(reversed(range(n)))]
            self.assertEqual(accelerate.gpu_request(a,b,20),accelerate.product(a,b,"cpu",1))

    def test_fused(self):
        model={"inputs":[[2,-1]],"layers":[{"weights":[[1,-1],[1,1]],"bias":[2,1],"activation":"relu"}]}
        with patch("accelerate.gpu_request",return_value=[[3,0]]) as gpu:
            self.assertEqual(accelerate.infer(model,"gpu",5),[[3,0]])
            self.assertEqual(gpu.call_args.args[-1],[2,1])
        with patch("accelerate.gpu_request",side_effect=RuntimeError("offline")):
            self.assertEqual(accelerate.infer(model,"auto",5),[[3,0]])
            with self.assertRaises(RuntimeError):
                accelerate.infer(model,"gpu",5)

    def test_network(self):
        network={"inputs":[[2,-1],[0,1]],"layers":[
            {"weights":[[1,0],[0,1]],"bias":[0,0],"activation":"relu"},
            {"weights":[[1,0],[0,1]],"bias":[1000,1000],"activation":"softmax"}]}
        result=accelerate.infer(network,"cpu",10)
        self.assertAlmostEqual(result[0][0],0.88079707798)
        self.assertAlmostEqual(result[1][1],0.73105857863)
        if os.getenv("NEXA_TEST_OPENCL")=="1":
            self.assertEqual(accelerate.infer(network,"gpu",20),result)
        network["layers"][1]["bias"]=[]
        with patch("accelerate.gpu_request") as request:
            with self.assertRaises(ValueError):
                accelerate.infer(network,"gpu",1)
            request.assert_not_called()

    def test_training(self):
        data={"inputs":[[-1],[1]],"labels":[0,1],"steps":1,
              "learning_rate":1.0,"layers":[{"weights":[[0,0]],"bias":[0,0],"activation":"softmax"}]}
        model=accelerate.train(data,"cpu",10)
        self.assertEqual(model["layers"][0]["weights"],[[-0.5,0.5]])
        self.assertLess(model["loss"][-1],model["loss"][0])
        self.assertEqual(data["layers"][0]["weights"],[[0,0]])
        if os.getenv("NEXA_TEST_OPENCL")=="1":
            self.assertEqual(accelerate.train(data,"gpu",20),model)
        with patch("accelerate.gpu_request") as gpu:
            for bad in ({"labels":[0,-1]},{"steps":0},{"learning_rate":float("nan")}):
                with self.assertRaises(ValueError):
                    accelerate.train(dict(data,**bad),"gpu",1)
            gpu.assert_not_called()

    def test_cpu(self):
        self.assertEqual(accelerate.product([[2, 3]], [[4], [5]], "cpu", 1), [[23.0]])

    def test_timed_out_worker(self):
        with patch("accelerate.subprocess.Popen") as launch:
            child = launch.return_value
            child.wait.side_effect = [subprocess.TimeoutExpired("opencl", 1), 1]
            self.assertEqual(accelerate.product([[2]], [[5]], "auto", 1), [[10.0]])
            child.kill.assert_called_once()

    def test_invalid_gpu_result(self):
        with patch("accelerate.gpu_request", return_value=[[0, 1]]):
            self.assertEqual(accelerate.product([[2]], [[5]], "auto", 1), [[10.0]])
            with self.assertRaises(ValueError):
                accelerate.product([[2]], [[5]], "matmul", 1)

    def test_input_rejected_before_launch(self):
        with patch("accelerate.gpu_request") as request:
            with self.assertRaises(ValueError):
                accelerate.product([[1,2]], [[1]], "auto", 1)
            request.assert_not_called()


if __name__=="__main__":
    unittest.main()
